use std::sync::RwLock;

use actix_web::{
    HttpResponse,
    web::{self, Data},
};
use maud::html;

use crate::{
    general_types::State,
    maud::{
        components::{
            convocatoria::last_convocatoria::last_convocatoria_view,
            footer::footer,
            head::{HeadProps, head_component},
            header::header,
        },
        pages::{
            general::header_items::header_items,
            not_found::component::{NotFoundComponentProps, not_found_component},
            oferta_practicas::{meta::meta, oferta_item_view::oferta_item_view},
        },
    },
    modules::{
        convocatorias::{
            application::{
                dtos::get_all_actives_params_dto::GetAllActivesParamsDto,
                get_all_actives::GetAllActives,
            },
            infrastructure::queries::mariadb_query::MariaDbQuery,
        },
        ofertas::{
            application::get_one_by_alias::GetOneByAlias,
            infrastructure::queries::mariadb_query::MariaDbQuery as MariaDbQueryOfertas,
        },
    },
};

pub async fn oferta_practicas(
    state: Data<RwLock<State>>,
    alias: web::Path<String>,
) -> HttpResponse {
    let mariadb_oferta_query = MariaDbQueryOfertas {};
    let get_one_by_alias = GetOneByAlias::new(&mariadb_oferta_query);

    let state = state.read().unwrap();

    let oferta = get_one_by_alias.execute(&state.db, alias.clone()).await;

    let mariadb_convocatoria_query = MariaDbQuery::new();
    let get_last_convocatoria = GetAllActives::new(mariadb_convocatoria_query);
    let last_convocatorias = get_last_convocatoria
        .execute(
            &state.db,
            GetAllActivesParamsDto {
                include_texto: false,
                limit: 10,
                offset: 0,
            },
        )
        .await;

    let last_convocatorias = match last_convocatorias {
        Ok(convocatorias) => convocatorias.into_iter().map(|conv| conv.into()).collect(),
        Err(_) => vec![],
    };

    match oferta {
        Some(oferta) => {
            let mut meta = meta();
            meta.insert("og:title".to_owned(), oferta.titulo.clone());
            let html = html! {
                (head_component(HeadProps {
                    title: oferta.titulo.clone(),
                    metadata: None,
                    alternative_metadata: Some(meta),
                    canonical: Some(format!("https://www.practicasperu.com/oferta_practicas/{}", oferta.alias.clone())),
                    scripts_extra: None,
                    css_extra: None,
                    include_analytics: true,
                    include_ads: true,
                    text_extra: None,
                }))
                (header(header_items()))
                section class="relative pt-24 sm:pt-28 pb-16 sm:pb-20 overflow-hidden bg-slate-950 min-h-screen" {
                    div class="absolute -top-24 -left-24 w-96 h-96 bg-rose-600/10 rounded-full blur-3xl pointer-events-none" { }
                    div class="absolute top-1/3 -right-24 w-80 h-80 bg-blue-600/10 rounded-full blur-3xl pointer-events-none" { }

                    div class="relative z-10 grid grid-cols-1 lg:grid-cols-[1fr_360px] xl:grid-cols-[1fr_400px] gap-6 lg:gap-8 items-start max-w-7xl mx-auto px-4 sm:px-6 lg:px-8" {
                        main class="min-w-0" {
                            (oferta_item_view(oferta))
                        }
                        aside class="min-w-0" {
                            (last_convocatoria_view(last_convocatorias))
                        }
                    }
                }
                (footer())
            };
            HttpResponse::Ok().body(html.into_string())
        }
        _ => {
            let content = html! {
                (head_component(HeadProps {
                    title: "Convocatoria no encontrada".to_string(),
                    metadata: None,
                    alternative_metadata: None,
                    canonical: Some(format!("https://www.practicasperu.com/oferta_practicas/{}", alias.into_inner())),
                    scripts_extra: None,
                    css_extra: None,
                    include_analytics: true,
                    include_ads: true,
                    text_extra: None,
                }))
                (header(header_items()))
                main class="pt-16" {
                    (
                        not_found_component(NotFoundComponentProps {
                            title: "Oferta no encontrada",
                            description: "La oferta de prácticas que estás buscando no existe o ha sido eliminada.",
                        })
                    )
                }
                (footer())
            };

            HttpResponse::NotFound()
                .content_type("text/html")
                .body(content.into_string())
        }
    }
}
