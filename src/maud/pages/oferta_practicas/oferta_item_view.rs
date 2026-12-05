use maud::{Markup, PreEscaped, html};
use time::{self, OffsetDateTime, PrimitiveDateTime};

use crate::{
    helpers::t_date_es::{TDate, format_date_human_es},
    modules::ofertas::domain::oferta::Oferta,
};

pub fn oferta_item_view(oferta: Oferta) -> Markup {
    // compara usando microsegundos
    let now = OffsetDateTime::now_utc();
    let expired = PrimitiveDateTime::new(now.date(), now.time()) > oferta.fecha_fin_oferta;

    let wrapper_class = "[&_ul]:list-disc [&_ul]:space-y-1.5 [&_ol]:list-decimal [&_ol]:space-y-1.5 [&_ul,&_ol]:pl-5 [&_p]:leading-relaxed [&_a]:text-rose-400 [&_a]:font-medium [&_a]:underline [&_a]:underline-offset-2 [&_a:hover]:text-rose-300 [&_a]:break-words [&_strong]:text-white [&_strong]:font-semibold [&_h3]:text-white [&_h3]:font-semibold [&_h3]:mt-3 [&_table]:w-full [&_table]:block [&_table]:overflow-x-auto leading-relaxed break-words";

    html!(
        div class="flex flex-col gap-6" {
            section class="bg-slate-900/70 backdrop-blur-xl p-5 sm:p-7 md:p-8 rounded-3xl border border-slate-800/80 shadow-xl shadow-black/25" {
                div class="flex flex-wrap items-center justify-between gap-2.5" {
                    @if expired {
                        div class="inline-flex items-center gap-2 bg-rose-500/10 text-rose-400 border border-rose-500/25 px-3 py-1 rounded-full font-semibold text-xs sm:text-sm" {
                            span class="size-2 rounded-full bg-rose-500" {}
                            "Finalizada"
                        }
                    } @else {
                        div class="inline-flex items-center gap-2 bg-emerald-500/10 text-emerald-400 border border-emerald-500/25 px-3 py-1 rounded-full font-semibold text-xs sm:text-sm" {
                            span class="size-2 rounded-full bg-emerald-400 animate-pulse" {}
                            "Abierta"
                        }
                    }
                    @if let Some(creado_en) = oferta.creado_en {
                        div class="inline-flex items-center gap-1.5 bg-slate-800/80 text-slate-300 border border-slate-700/70 px-3 py-1 rounded-full text-xs sm:text-sm" {
                            svg class="size-3.5 text-slate-400 shrink-0" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" {
                                path stroke="none" d="M0 0h24v24H0z" fill="none" {}
                                path d="M4 7a2 2 0 0 1 2 -2h12a2 2 0 0 1 2 2v12a2 2 0 0 1 -2 2h-12a2 2 0 0 1 -2 -2v-12z" {}
                                path d="M16 3v4" {}
                                path d="M8 3v4" {}
                                path d="M4 11h16" {}
                            }
                            span class="hidden sm:inline text-slate-400" { "Publicado el" }
                            span class="font-medium text-slate-200" { (format_date_human_es(&TDate::OffsetDateTime(creado_en))) }
                        }
                    }
                }

                div class="flex flex-col sm:flex-row gap-4 sm:gap-5 items-start sm:items-center mt-5 pb-6 border-b border-slate-800/80" {
                    img src=(format!("/public/images/organizaciones/{}", oferta.logo_org)) class="size-16 sm:size-20 bg-white p-2 rounded-2xl object-contain shrink-0 shadow-md ring-1 ring-white/15" alt=(format!("Logo de {}", oferta.nombre_org));
                    div class="min-w-0" {
                        h1 class="text-2xl sm:text-3xl md:text-4xl font-extrabold tracking-tight text-white leading-tight" {
                            (oferta.titulo)
                        }
                        p class="text-sky-400 font-semibold text-base sm:text-lg mt-1.5" {
                            (oferta.nombre_org)
                        }
                    }
                }

                div class="grid grid-cols-1 sm:grid-cols-2 gap-3.5 sm:gap-4 mt-6" {
                    div class="flex items-center gap-3.5 p-4 bg-purple-500/10 rounded-2xl border border-purple-500/20" {
                        div class="size-11 rounded-xl bg-purple-500/15 border border-purple-500/25 flex items-center justify-center shrink-0 text-purple-400" {
                            (PreEscaped("<svg xmlns=\"http://www.w3.org/2000/svg\" class=\"size-6\" viewBox=\"0 0 24 24\" fill=\"none\" stroke=\"currentColor\" stroke-width=\"2\" stroke-linecap=\"round\" stroke-linejoin=\"round\"><path stroke=\"none\" d=\"M0 0h24v24H0z\" fill=\"none\" /><path d=\"M22 9l-10 -4l-10 4l10 4l10 -4v6\" /><path d=\"M6 10.6v5.4a6 3 0 0 0 12 0v-5.4\" /></svg>"))
                        }
                        div class="flex flex-col min-w-0" {
                            p class="text-xs uppercase tracking-wider text-slate-400 font-semibold" {
                                "Modalidad de prácticas"
                            }
                            p class="text-sm sm:text-base font-semibold text-white mt-0.5" {
                                @match oferta.modalidad_practicas {
                                    0 => "Pre profesional",
                                    1 => "Profesional",
                                    2 =>  "Pre y profesional",
                                    _ =>  ""
                                }
                            }
                        }
                    }

                    div class="flex items-center gap-3.5 p-4 bg-fuchsia-500/10 rounded-2xl border border-fuchsia-500/20" {
                        div class="size-11 rounded-xl bg-fuchsia-500/15 border border-fuchsia-500/25 flex items-center justify-center shrink-0 text-fuchsia-400" {
                            (PreEscaped("<svg xmlns=\"http://www.w3.org/2000/svg\" class=\"size-6\" viewBox=\"0 0 24 24\" fill=\"none\" stroke=\"currentColor\" stroke-width=\"2\" stroke-linecap=\"round\" stroke-linejoin=\"round\"><path stroke=\"none\" d=\"M0 0h24v24H0z\" fill=\"none\" /><path d=\"M9 7m-4 0a4 4 0 1 0 8 0a4 4 0 1 0 -8 0\" /><path d=\"M3 21v-2a4 4 0 0 1 4 -4h4a4 4 0 0 1 4 4v2\" /><path d=\"M16 3.13a4 4 0 0 1 0 7.75\" /><path d=\"M21 21v-2a4 4 0 0 0 -3 -3.85\" /></svg>"))
                        }
                        div class="flex flex-col min-w-0" {
                            p class="text-xs uppercase tracking-wider text-slate-400 font-semibold" {
                                "Dirigido a"
                            }
                            p class="text-sm sm:text-base font-semibold text-white mt-0.5" {
                                (oferta.niveles)
                            }
                        }
                    }

                    div class="flex items-center gap-3.5 p-4 bg-sky-500/10 rounded-2xl border border-sky-500/20" {
                        div class="size-11 rounded-xl bg-sky-500/15 border border-sky-500/25 flex items-center justify-center shrink-0 text-sky-400" {
                            (PreEscaped("<svg xmlns=\"http://www.w3.org/2000/svg\" class=\"size-6\" viewBox=\"0 0 24 24\" fill=\"none\" stroke=\"currentColor\" stroke-width=\"2\" stroke-linecap=\"round\" stroke-linejoin=\"round\"><path stroke=\"none\" d=\"M0 0h24v24H0z\" fill=\"none\" /><path d=\"M9 11a3 3 0 1 0 6 0a3 3 0 0 0 -6 0\" /><path d=\"M17.657 16.657l-4.243 4.243a2 2 0 0 1 -2.827 0l-4.244 -4.243a8 8 0 1 1 11.314 0\" /></svg>"))
                        }
                        div class="flex flex-col min-w-0" {
                            p class="text-xs uppercase tracking-wider text-slate-400 font-semibold" {
                                "Lugar"
                            }
                            p class="text-sm sm:text-base font-semibold text-white mt-0.5" {
                                (oferta.distrito) ", " (oferta.region)
                            }
                        }
                    }

                    div class="flex items-center gap-3.5 p-4 bg-emerald-500/10 rounded-2xl border border-emerald-500/20" {
                        div class="size-11 rounded-xl bg-emerald-500/15 border border-emerald-500/25 flex items-center justify-center shrink-0 text-emerald-400" {
                            (PreEscaped("<svg xmlns=\"http://www.w3.org/2000/svg\" class=\"size-6\" viewBox=\"0 0 24 24\" fill=\"none\" stroke=\"currentColor\" stroke-width=\"2\" stroke-linecap=\"round\" stroke-linejoin=\"round\"><path stroke=\"none\" d=\"M0 0h24v24H0z\" fill=\"none\" /><path d=\"M9 12a3 3 0 1 0 6 0a3 3 0 0 0 -6 0\" /><path d=\"M3 8a2 2 0 0 1 2 -2h14a2 2 0 0 1 2 2v8a2 2 0 0 1 -2 2h-14a2 2 0 0 1 -2 -2l0 -8\" /><path d=\"M18 12h.01\" /><path d=\"M6 12h.01\" /></svg>"))
                        }
                        div class="flex flex-col min-w-0" {
                            p class="text-xs uppercase tracking-wider text-slate-400 font-semibold" {
                                "Subvención"
                            }
                            p class="text-sm sm:text-base font-semibold text-emerald-300 mt-0.5" {
                                "S/."(oferta.subvencion)
                            }
                        }
                    }
                }
            }

            section class="bg-slate-900/70 backdrop-blur-xl p-5 sm:p-7 rounded-3xl border border-slate-800/80 shadow-lg shadow-black/20" {
                div class="flex flex-col gap-3.5" {
                    h3 class="text-base sm:text-lg font-bold text-white flex items-center gap-2.5" {
                        span class="w-1 h-5 rounded-full bg-purple-400" {}
                        "Contenido"
                    }
                    ul class="grid grid-cols-1 sm:grid-cols-2 gap-2.5 text-sm sm:text-base" {
                        li {
                            a href="#info" class="flex items-center gap-2.5 px-3.5 py-2.5 rounded-xl bg-slate-800/50 hover:bg-rose-500/10 border border-slate-800 hover:border-rose-500/30 text-slate-200 hover:text-white font-medium transition-all" {
                                span class="text-rose-400 font-bold" { (PreEscaped("&#x279C;")) }
                                span { "Información de las prácticas" }
                            }
                        }
                        li {
                            a href="#como-postular" class="flex items-center gap-2.5 px-3.5 py-2.5 rounded-xl bg-slate-800/50 hover:bg-rose-500/10 border border-slate-800 hover:border-rose-500/30 text-slate-200 hover:text-white font-medium transition-all" {
                                span class="text-rose-400 font-bold" { (PreEscaped("&#x279C;")) }
                                span { "Cómo postular" }
                            }
                        }
                        @if oferta.bases.is_some() {
                            li {
                                a href="#bases" class="flex items-center gap-2.5 px-3.5 py-2.5 rounded-xl bg-slate-800/50 hover:bg-rose-500/10 border border-slate-800 hover:border-rose-500/30 text-slate-200 hover:text-white font-medium transition-all" {
                                    span class="text-rose-400 font-bold" { (PreEscaped("&#x279C;")) }
                                    span { "Bases de la convocatoria" }
                                }
                            }
                        }
                        @if oferta.extra_info.is_some() {
                            li {
                                a href="#info-adicional" class="flex items-center gap-2.5 px-3.5 py-2.5 rounded-xl bg-slate-800/50 hover:bg-rose-500/10 border border-slate-800 hover:border-rose-500/30 text-slate-200 hover:text-white font-medium transition-all" {
                                    span class="text-rose-400 font-bold" { (PreEscaped("&#x279C;")) }
                                    span { "Información adicional" }
                                }
                            }
                        }
                        li {
                            a href="#recomendaciones" class="flex items-center gap-2.5 px-3.5 py-2.5 rounded-xl bg-slate-800/50 hover:bg-rose-500/10 border border-slate-800 hover:border-rose-500/30 text-slate-200 hover:text-white font-medium transition-all" {
                                span class="text-rose-400 font-bold" { (PreEscaped("&#x279C;")) }
                                span { "Recomendaciones para postular" }
                            }
                        }
                    }
                }
            }

            section class="scroll-mt-24 bg-slate-900/70 backdrop-blur-xl p-5 sm:p-7 md:p-8 rounded-3xl border border-slate-800/80 shadow-lg shadow-black/20 target:ring-2 target:ring-rose-500/70 target:border-rose-500/50 transition-all" id="info" {
                div class=(format!("flex flex-col gap-6 divide-y divide-slate-800/80 {}", wrapper_class)) {
                    div class="flex flex-col gap-2.5" {
                        h2 class="text-lg sm:text-xl font-bold text-white flex items-center gap-2.5" {
                            span class="w-1 h-5 rounded-full bg-sky-400" {}
                            "Formación académica"
                        }
                        p class="text-sm sm:text-base text-slate-300 leading-relaxed" {
                            (oferta.formacion)
                        }
                    }
                    @if let Some(funciones) = oferta.funciones {
                        div class="flex flex-col gap-2.5 pt-6" {
                            h2 class="text-lg sm:text-xl font-bold text-white flex items-center gap-2.5" {
                                span class="w-1 h-5 rounded-full bg-sky-400" {}
                                "Funciones"
                            }
                            div class="text-sm sm:text-base text-slate-300" {
                                (PreEscaped(funciones))
                            }
                        }
                    }
                    @if let Some(lugar_practicas) = oferta.lugar_practicas {
                        div class="flex flex-col gap-2.5 pt-6" {
                            h2 class="text-lg sm:text-xl font-bold text-white flex items-center gap-2.5" {
                                span class="w-1 h-5 rounded-full bg-sky-400" {}
                                "Lugar de prácticas"
                            }
                            div class="text-sm sm:text-base text-slate-300" {
                                (PreEscaped(lugar_practicas))
                            }
                        }
                    }
                }
            }

            @if let Some(como_postular) = oferta.como_postular {
                section class="scroll-mt-24 bg-gradient-to-br from-rose-950/40 via-slate-900/85 to-slate-900/95 backdrop-blur-xl p-5 sm:p-7 md:p-8 rounded-3xl border border-rose-500/25 shadow-xl shadow-rose-950/20 target:ring-2 target:ring-rose-500/70 transition-all" id="como-postular" {
                    div class=(format!("flex flex-col gap-3 {}", wrapper_class)) {
                        h2 class="text-lg sm:text-xl font-bold text-white flex items-center gap-2.5" {
                            span class="w-1 h-5 rounded-full bg-rose-500" {}
                            "Cómo postular"
                        }
                        div class="text-sm sm:text-base text-slate-200" {
                            (PreEscaped(como_postular))
                        }
                    }
                }
            }

            @if let Some(extra_info) = oferta.extra_info {
                section class="scroll-mt-24 bg-slate-900/70 backdrop-blur-xl p-5 sm:p-7 md:p-8 rounded-3xl border border-slate-800/80 shadow-lg shadow-black/20 target:ring-2 target:ring-rose-500/70 transition-all" id="info-adicional" {
                    div class=(format!("flex flex-col gap-3 {}", wrapper_class)) {
                        h2 class="text-lg sm:text-xl font-bold text-white flex items-center gap-2.5" {
                            span class="w-1 h-5 rounded-full bg-amber-400" {}
                            "Información adicional"
                        }
                        div class="text-sm sm:text-base text-slate-300" {
                            (PreEscaped(extra_info))
                        }
                    }
                }
            }

            @if let Some(bases) = oferta.bases {
                section class="scroll-mt-24 bg-slate-900/70 backdrop-blur-xl p-5 sm:p-7 md:p-8 rounded-3xl border border-slate-800/80 shadow-lg shadow-black/20 target:ring-2 target:ring-rose-500/70 transition-all" id="bases" {
                    div class=(format!("flex flex-col gap-3 {}", wrapper_class)) {
                        h2 class="text-lg sm:text-xl font-bold text-white flex items-center gap-2.5" {
                            span class="w-1 h-5 rounded-full bg-rose-400" {}
                            "Bases de la convocatoria"
                        }
                        div class="text-sm sm:text-base text-slate-300" {
                            (PreEscaped(bases))
                        }
                    }
                }
            }

            section class="scroll-mt-24 bg-gradient-to-br from-sky-950/35 via-slate-900/80 to-slate-900/95 backdrop-blur-xl p-5 sm:p-7 md:p-8 rounded-3xl border border-sky-500/20 shadow-lg shadow-black/20 target:ring-2 target:ring-rose-500/70 transition-all" id="recomendaciones" {
                div class="flex flex-col gap-4" {
                    h2 class="text-lg sm:text-xl font-bold text-white flex items-center gap-2.5 leading-snug" {
                        span class="w-1 h-5 rounded-full bg-sky-400 shrink-0" {}
                        "Recomendaciones para postular a prácticas en el sector público peruano"
                    }
                    ul class="space-y-2.5 text-sm sm:text-base text-slate-300 list-disc pl-5 leading-relaxed" {
                        li {
                            "Revisa cuidadosamente los requisitos, fechas, documentos y condiciones de postulación."
                        }
                        li {
                            "Ten listos los archivos solicitados (CV, constancia de estudios, DNI, etc.)."
                        }
                        li {
                            "Envía tu postulación en la fecha indicada o según las condiciones de la entidad."
                        }
                        li {
                            "Consulta los resultados en el medio indicado: página web oficial o redes sociales de la entidad."
                        }
                    }
                }
            }
        }
    )
}
