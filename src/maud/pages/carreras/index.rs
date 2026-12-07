use std::sync::RwLock;

use actix_web::web::Data;
use maud::{Markup, html};

use crate::{
    general_types::State,
    load_json,
    maud::{
        components::{
            footer::footer,
            head::{HeadProps, head_component},
            header::header,
        },
        pages::{
            carreras::{hero, meta::meta},
            general::header_items::header_items,
        },
    },
    types::carreras::Carreras,
};

pub async fn carreras_view(state: Data<RwLock<State>>) -> Markup {
    // let state = state.read().unwrap();

    let carreras = load_json!("../../../../assets/json/carreras.json", Vec<Carreras>);

    html! {
        (head_component(HeadProps {
            title: "Lista de carreras".to_owned(),
            metadata: Some(meta()),
            alternative_metadata: None,
            canonical: Some("https://www.practicasperupro.com/carreras".to_owned()),
            scripts_extra: None,
            css_extra: None,
            include_analytics: true,
            include_ads: true,
            text_extra: None,
        }))
        (header(header_items()))
        (hero::hero())
        section class="pt-6 pb-16 sm:pb-20 bg-slate-950 min-h-[60vh]" {
            div class="max-w-7xl mx-auto px-4 sm:px-6 lg:px-8" {
                main class="flex-1" {
                    div class="grid grid-cols-1 sm:grid-cols-2 lg:grid-cols-3 gap-4 sm:gap-5" {
                        @for (index, carrera) in carreras.iter().enumerate() {
                            @let carrera_name = carrera.nombre.clone();
                            a
                                href=(format!("/carrera/{}", carrera.id))
                                class="group bg-slate-900/70 backdrop-blur-xl p-4 sm:p-5 rounded-2xl border border-slate-800/80 grid grid-cols-[64px_1fr] sm:grid-cols-[72px_1fr] gap-4 items-center relative hover:-translate-y-1 hover:bg-rose-500/10 hover:border-rose-500/40 transition-all duration-300 shadow-md shadow-black/20"
                                target="_blank" {
                                    @if index < 3 {
                                        div class="absolute top-4 right-4 size-2.5 bg-rose-500 rounded-full animate-pulse" { }
                                    }
                                    div class="flex flex-col gap-1 justify-center min-w-0 pr-4" {
                                        h3 class="font-bold text-base sm:text-lg text-white group-hover:text-rose-300 transition-colors line-clamp-2 leading-snug" {
                                            (carrera_name)
                                        }
                                        p class="text-sky-400 text-xs sm:text-sm font-semibold" {
                                            (format!("{} vacantes", 20))
                                        }
                                    }
                                }
                        }
                    }
                }
            }
        }
        (footer())
    }
}
