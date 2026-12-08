use maud::{Markup, html};

use crate::{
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

pub async fn carreras_view() -> Markup {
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
                        @for carrera in carreras.iter() {
                            a
                                href=(format!("/carrera/{}", carrera.alias))
                                class="group bg-slate-900/70 backdrop-blur-xl p-4 sm:p-5 rounded-2xl border border-slate-800/80 grid grid-cols-[64px_1fr] sm:grid-cols-[72px_1fr] gap-4 items-center relative hover:-translate-y-1 hover:bg-rose-500/10 hover:border-rose-500/40 transition-all duration-300 shadow-md shadow-black/20"
                                target="_blank" {
                                    svg xmlns="http://www.w3.org/2000/svg" class="rounded-lg p-2 bg-white/10" width="49" height="49" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round" {
                                        path stroke="none" d="M0 0h24v24H0z" fill="none" {}
                                        path d="M22 9l-10 -4l-10 4l10 4l10 -4v6" {}
                                        path d="M6 10.6v5.4a6 3 0 0 0 12 0v-5.4" {}
                                    }
                                    div class="flex flex-col gap-1 justify-center min-w-0 pr-4" {
                                        h3 class="font-bold text-base sm:text-lg text-white group-hover:text-rose-300 transition-colors line-clamp-2 leading-snug" {
                                            (carrera.nombre)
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
