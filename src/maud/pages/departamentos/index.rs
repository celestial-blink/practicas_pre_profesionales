use std::sync::RwLock;

use actix_web::web::Data;
use maud::{Markup, html};

use crate::{
    general_types::State,
    helpers::t_get_departamento::get_departamento_by_id,
    maud::{
        components::{
            footer::footer,
            head::{HeadProps, head_component},
            header::header,
        },
        pages::{
            departamentos::{hero, meta::meta},
            general::header_items::header_items,
        },
    },
    modules::ofertas::{
        application::get_count_ofertas_by_departamento,
        infrastructure::queries::mariadb_query::MariaDbQuery,
    },
};

struct DepartamentosResult {
    pub vacantes: rust_decimal::Decimal,
    pub departamento: String,
    pub alias: String,
}

pub async fn departamentos_view(state: Data<RwLock<State>>) -> Markup {
    let infrastructure = MariaDbQuery::new();
    let get_count_ofertas =
        get_count_ofertas_by_departamento::GetCountOfertasByDepartamento::new(infrastructure);

    let state = state.read().unwrap();

    let ofertas = get_count_ofertas.execute(&state.db).await;

    let departamentos: Vec<DepartamentosResult> = match ofertas {
        Ok(ofertas) => ofertas
            .into_iter()
            .map(|oferta| {
                let departamento = get_departamento_by_id(oferta.id_departamento as u32);
                if departamento.is_some() {
                    let departamento = departamento.unwrap();
                    DepartamentosResult {
                        vacantes: oferta.vacantes,
                        departamento: departamento.nombre,
                        alias: departamento.alias,
                    }
                } else {
                    DepartamentosResult {
                        vacantes: rust_decimal::Decimal::from(0),
                        departamento: "".to_owned(),
                        alias: "".to_owned(),
                    }
                }
            })
            .collect(),
        Err(_) => vec![],
    };

    let total_vacantes: rust_decimal::Decimal = departamentos.iter().map(|d| d.vacantes).sum();
    let total_vacantes_lima: rust_decimal::Decimal = departamentos
        .iter()
        .filter(|d| d.alias == "lima")
        .map(|d| d.vacantes)
        .sum();
    let total_vacantes_provincias: rust_decimal::Decimal = departamentos
        .iter()
        .filter(|d| d.alias != "lima")
        .map(|d| d.vacantes)
        .sum();

    html! {
        (head_component(HeadProps {
            title: "Lista de departamentos en el Perú - Prácticas Pre y Profesionales en Perú".to_owned(),
            metadata: Some(meta()),
            alternative_metadata: None,
            canonical: Some("https://www.practicasperupro.com/departamentos".to_owned()),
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
                main class="flex flex-col gap-8 sm:gap-10" {
                    div class="grid grid-cols-1 md:grid-cols-3 gap-4 sm:gap-6" {
                        div class="bg-slate-900/70 backdrop-blur-xl p-5 sm:p-6 rounded-2xl border border-slate-800/80 flex items-center gap-4 shadow-lg shadow-black/20" {
                            div class="size-12 rounded-xl bg-rose-500/10 border border-rose-500/25 flex items-center justify-center shrink-0 text-rose-400" {
                                svg class="size-6" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" {
                                    path stroke="none" d="M0 0h24v24H0z" fill="none" { }
                                    path d="M4 21v-15c0 -1 1 -2 2 -2h5c1 0 2 1 2 2v15" { }
                                    path d="M16 8h2c1 0 2 1 2 2v11" { }
                                    path d="M3 21h18" { }
                                    path d="M10 12v.01" { }
                                    path d="M10 16v.01" { }
                                    path d="M10 8v.01" { }
                                    path d="M7 12v.01" { }
                                    path d="M7 16v.01" { }
                                    path d="M7 8v.01" { }
                                    path d="M17 12v.01" { }
                                    path d="M17 16v.01" { }
                                }
                            }
                            div class="flex flex-col min-w-0" {
                                p class="text-2xl sm:text-3xl font-extrabold text-white" {
                                    (total_vacantes)
                                }
                                span class="text-xs sm:text-sm text-slate-400 font-medium" { "Total de vacantes" }
                            }
                        }
                        div class="bg-slate-900/70 backdrop-blur-xl p-5 sm:p-6 rounded-2xl border border-slate-800/80 flex items-center gap-4 shadow-lg shadow-black/20" {
                            div class="size-12 rounded-xl bg-purple-500/10 border border-purple-500/25 flex items-center justify-center shrink-0 text-purple-400" {
                                svg class="size-6" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" {
                                    path stroke="none" d="M0 0h24v24H0z" fill="none" { }
                                    path d="M4 21v-15c0 -1 1 -2 2 -2h5c1 0 2 1 2 2v15" { }
                                    path d="M16 8h2c1 0 2 1 2 2v11" { }
                                    path d="M3 21h18" { }
                                    path d="M10 12v.01" { }
                                    path d="M10 16v.01" { }
                                    path d="M10 8v.01" { }
                                    path d="M7 12v.01" { }
                                    path d="M7 16v.01" { }
                                    path d="M7 8v.01" { }
                                    path d="M17 12v.01" { }
                                    path d="M17 16v.01" { }
                                }
                            }
                            div class="flex flex-col min-w-0" {
                                p class="text-2xl sm:text-3xl font-extrabold text-white" {
                                    (total_vacantes_lima)
                                }
                                span class="text-xs sm:text-sm text-slate-400 font-medium" { "Vacantes en Lima" }
                            }
                        }
                        div class="bg-slate-900/70 backdrop-blur-xl p-5 sm:p-6 rounded-2xl border border-slate-800/80 flex items-center gap-4 shadow-lg shadow-black/20" {
                            div class="size-12 rounded-xl bg-emerald-500/10 border border-emerald-500/25 flex items-center justify-center shrink-0 text-emerald-400" {
                                svg class="size-6" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" {
                                    path stroke="none" d="M0 0h24v24H0z" fill="none" { }
                                    path d="M3 7l6 -3l6 3l6 -3v13l-6 3l-6 -3l-6 3v-13" { }
                                    path d="M9 4v13" { }
                                    path d="M15 7v13" { }
                                }
                            }
                            div class="flex flex-col min-w-0" {
                                p class="text-2xl sm:text-3xl font-extrabold text-white" {
                                    (total_vacantes_provincias)
                                }
                                span class="text-xs sm:text-sm text-slate-400 font-medium" { "Vacantes en Provincias" }
                            }
                        }
                    }

                    div class="grid grid-cols-1 sm:grid-cols-2 lg:grid-cols-3 gap-4 sm:gap-5" {
                        @for (index, departamento) in departamentos.iter().enumerate() {
                            a href=(format!("/departamento/{}", departamento.alias)) class="group bg-slate-900/70 backdrop-blur-xl p-5 sm:p-6 rounded-2xl border border-slate-800/80 flex items-center justify-between gap-4 relative hover:-translate-y-1 hover:bg-rose-500/10 hover:border-rose-500/40 transition-all duration-300 shadow-md shadow-black/20" target="_blank" {
                                @if !departamento.alias.is_empty() {
                                    div class="flex flex-col gap-1 min-w-0" {
                                        h3 class="font-bold text-base sm:text-lg text-white group-hover:text-rose-300 transition-colors truncate" {
                                            (departamento.departamento)
                                        }
                                        p class="text-sky-400 text-xs sm:text-sm font-semibold" {
                                            (format!("{} vacantes", departamento.vacantes))
                                        }
                                    }
                                    div class="flex items-center gap-2 shrink-0" {
                                        @if index < 3 {
                                            span class="size-2.5 bg-rose-500 rounded-full animate-pulse" { }
                                        }
                                        svg class="size-5 text-slate-500 group-hover:text-rose-400 group-hover:translate-x-0.5 transition-all" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" {
                                            path stroke="none" d="M0 0h24v24H0z" fill="none" {}
                                            path d="M9 6l6 6l-6 6" {}
                                        }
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
