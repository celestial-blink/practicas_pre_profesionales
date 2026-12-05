use std::sync::RwLock;

use actix_web::{
    HttpResponse,
    web::{self, Data},
};
use maud::html;

use crate::{
    general_types::State,
    helpers::t_get_formacion::get_formacion_by_alias,
    maud::{
        components::{
            footer::footer,
            head::{HeadProps, head_component},
            header::header,
        },
        pages::{
            busqueda::top_search::{TopSearchProps, top_search},
            formacion::{
                aside_filters::{AsideFiltersProps, aside_filters},
                hero::{HeroProps, hero},
                main::{MainProps, main},
                meta::meta,
            },
            general::header_items::header_items,
            not_found::component::{NotFoundComponentProps, not_found_component},
        },
    },
    modules::ofertas::{
        application::{
            dtos::ofertas_filter_params_dto::OfertasFilterParamsDto, ofertas_filter::OfertasFilter,
        },
        infrastructure::queries::mariadb_query::MariaDbQuery,
    },
    types::formacion_academica::FormacionAcademica,
};

pub async fn formacion_view(
    state: Data<RwLock<State>>,
    query: serde_qs::actix::QsQuery<OfertasFilterParamsDto>,
    alias: web::Path<String>,
) -> HttpResponse {
    let target_formacion = get_formacion_by_alias(&alias);

    if target_formacion.is_none() {
        let content = html! {
            (head_component(HeadProps {
                title: "Formacion no encontrada".to_string(),
                metadata: None,
                alternative_metadata: None,
                canonical: Some(format!("https://www.practicasperu.com/formacion/{}", alias.into_inner())),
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
                        title: "Formacion no encontrada",
                        description: "La formacion que estás buscando no existe o ha sido eliminada.",
                    })
                )
            }
            (footer())
        };
        return HttpResponse::NotFound()
            .content_type("text/html")
            .body(content.into_string());
    }

    let FormacionAcademica { id, nombre, .. } = target_formacion.unwrap();

    let mut query_clone = query.clone();
    query_clone.niveles = Some(vec![id as i8]);
    query_clone.modalidad_practicas = match id {
        1 | 3 => Some(0), // Pre profesionales
        _ => Some(1),     // Profesionales
    };

    let limit = 2;
    let infrastructure = MariaDbQuery::new();
    let oferta_filter = OfertasFilter::new(&infrastructure);

    let state = state.read().unwrap();

    let oferta_result = oferta_filter
        .execute(&state.db, query_clone.clone().into_inner(), limit)
        .await;

    let practicas_type = match id {
        1 | 3 => "Pre profesionales",
        _ => "Profesionales",
    };

    if oferta_result.is_err() {
        return HttpResponse::InternalServerError().body(oferta_result.err().unwrap());
    }
    let oferta_result = oferta_result.unwrap();

    let mut meta = meta();
    meta.insert(
        "og:title".to_owned(),
        format!("Prácticas Pre y Profesionales para {}", nombre),
    );

    let markup = html!(
            (head_component(HeadProps {
            title: format!("Prácticas pre y profesionales para {} - Prácticas Pre y Profesionales en Perú", nombre),
            metadata: None,
            alternative_metadata: Some(meta),
            canonical: Some(format!("https://www.practicasperupro.com/formacion/{}", alias)),
            scripts_extra: Some(vec!["/public/js/pages/busqueda.js".to_owned()]),
            css_extra: None,
            include_analytics: true,
            include_ads: true,
            text_extra: Some(vec![
                format!("<script>const organizaciones = {};</script>", serde_json::to_string(&state.cache.organizaciones).unwrap())
            ])
        }))
        (header(header_items()))
        (hero(HeroProps {
            title: format!("Prácticas {} para {}", practicas_type, nombre),
            description: format!("Prácticas que se ajustan a tu etapa académica. Filtra por carrera, ciudad y modalidad."),
        }))
        section class="pt-4 pb-16 sm:pb-20 bg-slate-950 min-h-[60vh]" {
            div class="flex flex-col gap-6 max-w-7xl mx-auto px-4 sm:px-6 lg:px-8" {
                (top_search(TopSearchProps {
                    query_params: &query_clone,
                }))
                div class="grid grid-cols-1 lg:grid-cols-[300px_1fr] gap-6 lg:gap-8 items-start" {
                    aside class="min-w-0" {
                        (aside_filters(AsideFiltersProps {
                            organizaciones: &state.cache.organizaciones,
                            query_params: &query_clone,
                        }))
                    }
                    main class="min-w-0" {
                        (main(MainProps {
                            total_ofertas: oferta_result.total_activas as u32,
                            ofertas: oferta_result.ofertas_activas,
                            ofertas_vencidas: oferta_result.ofertas_vencidas,
                            per_page: limit as u32,
                            query_params: &query_clone,
                            limit,
                            organizaciones: &state.cache.organizaciones,
                        }))
                    }
                }
            }
        }
        (footer())
    );

    HttpResponse::Ok().body(markup)
}
