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
            convocatorias_practicas::{convocatoria_item::convocatoria_item_view, meta::meta},
            general::header_items::header_items,
            not_found::component::{NotFoundComponentProps, not_found_component},
        },
    },
    modules::convocatorias::{
        application::{
            dtos::get_all_actives_params_dto::GetAllActivesParamsDto,
            get_all_actives::GetAllActives, get_one_by_alias::GetOneByAlias,
        },
        infrastructure::queries::mariadb_query::MariaDbQuery,
    },
};

pub async fn convocatorias_practicas(
    state: Data<RwLock<State>>,
    alias: web::Path<String>,
) -> HttpResponse {
    let query_repository = MariaDbQuery::new();
    let get_one_by_alias = GetOneByAlias::new(&query_repository);

    let state = state.read().unwrap();

    let convocatoria = get_one_by_alias
        .execute(&state.db, alias.into_inner())
        .await;

    if convocatoria.is_ok() {
        let params = GetAllActivesParamsDto {
            offset: 0,
            limit: 10,
            include_texto: false,
        };

        let get_all_actives = GetAllActives::new(query_repository);
        let convocatorias = get_all_actives.execute(&state.db, params).await;

        let convocatorias = match convocatorias {
            Ok(convocatorias) => convocatorias
                .into_iter()
                .filter(|conv| conv.id != convocatoria.as_ref().unwrap().id)
                .map(|conv| conv.into())
                .collect(),
            Err(_) => vec![],
        };

        let mut meta = meta();
        let og_title = format!(
            "{} - Prácticas Pre y Profesionales Perú",
            convocatoria.as_ref().unwrap().titulo
        );
        meta.insert("og:title".to_owned(), og_title.clone());

        let content = html! {
            (head_component(HeadProps {
                title: og_title,
                metadata: None,
                alternative_metadata: Some(meta),
                canonical: Some(format!("https://practicasperu.com/convocatorias_practicas/{}", convocatoria.as_ref().unwrap().alias)),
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
                        (convocatoria_item_view(convocatoria.unwrap()))
                    }
                    aside class="min-w-0" {
                        (last_convocatoria_view(convocatorias))
                    }
                }
            }
            (footer())
        };

        HttpResponse::Ok().body(content.into_string())
    } else {
        let content = html! {
            (head_component(HeadProps {
                title: "Convocatoria no encontrada".to_string(),
                metadata: None,
                alternative_metadata: None,
                canonical: Some("https://practicasperu.com/convocatorias_practicas".to_string()),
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
                        title: "Convocatoria no encontrada",
                        description: "La convocatoria que buscas no existe o ha sido eliminada.",
                    })
                )
            }
            (footer())
        };

        HttpResponse::NotFound().body(content.into_string())
    }
}
