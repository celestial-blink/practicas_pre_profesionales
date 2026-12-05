use maud::{Markup, PreEscaped, html};
use time::{self, OffsetDateTime, PrimitiveDateTime};

use crate::modules::convocatorias::domain::convocatoria::Convocatoria;

pub fn convocatoria_item_view(convocatoria: Convocatoria) -> Markup {
    // compara usando microsegundos
    let now = OffsetDateTime::now_utc();
    let expired = PrimitiveDateTime::new(now.date(), now.time()) > convocatoria.fin_convocatoria;

    let wrapper_class = "[&_ul]:list-disc [&_ul]:space-y-1.5 [&_ol]:list-decimal [&_ol]:space-y-1.5 [&_ul,&_ol]:pl-5 [&_p]:leading-relaxed [&_a]:text-rose-400 [&_a]:font-medium [&_a]:underline [&_a]:underline-offset-2 [&_a:hover]:text-rose-300 [&_a]:break-words [&_strong]:text-white [&_strong]:font-semibold [&_h3]:text-white [&_h3]:font-semibold [&_h3]:mt-3 [&_table]:w-full [&_table]:block [&_table]:overflow-x-auto leading-relaxed break-words";

    html!(
        div class="flex flex-col gap-6" {
            section class="bg-slate-900/70 backdrop-blur-xl p-5 sm:p-7 md:p-8 rounded-3xl border border-slate-800/80 shadow-xl shadow-black/25" {
                div class="pb-6 border-b border-slate-800/80" {
                    @if expired {
                        div class="inline-flex items-center gap-2 bg-rose-500/10 text-rose-400 border border-rose-500/25 px-3 py-1 rounded-full font-semibold text-xs sm:text-sm mb-4" {
                            span class="size-2 rounded-full bg-rose-500" {}
                            "Convocatoria finalizada"
                        }
                    } @else {
                        div class="inline-flex items-center gap-2 bg-emerald-500/10 text-emerald-400 border border-emerald-500/25 px-3 py-1 rounded-full font-semibold text-xs sm:text-sm mb-4" {
                            span class="size-2 rounded-full bg-emerald-400 animate-pulse" {}
                            "Convocatoria abierta"
                        }
                    }
                    h1 class="text-2xl sm:text-3xl md:text-4xl font-extrabold tracking-tight text-white leading-tight" {
                        (convocatoria.titulo)
                    }
                    p class="text-sky-400 font-semibold text-base sm:text-lg mt-2" {
                        (convocatoria.nombre_org)
                    }
                }

                div class="flex flex-col gap-6 mt-6" {
                    p class="text-slate-300 text-sm sm:text-base md:text-lg leading-relaxed" {
                        "Hay " span class="text-white font-bold" { (convocatoria.vacantes) } " vacantes para practicantes " span class="text-white font-bold" { (convocatoria.modalidades) } " en " span class="text-white font-bold" { (convocatoria.nombre_org) } ", carreras requeridas: " (convocatoria.carreras) "."
                    }

                    div class="grid grid-cols-1 sm:grid-cols-2 lg:grid-cols-3 gap-3.5 sm:gap-4" {
                        div class="flex items-center gap-3.5 p-4 bg-purple-500/10 rounded-2xl border border-purple-500/20" {
                            div class="size-11 rounded-xl bg-purple-500/15 border border-purple-500/25 flex items-center justify-center shrink-0 text-purple-400" {
                                (PreEscaped("<svg xmlns=\"http://www.w3.org/2000/svg\" class=\"size-6\" viewBox=\"0 0 24 24\" fill=\"none\" stroke=\"currentColor\" stroke-width=\"2\" stroke-linecap=\"round\" stroke-linejoin=\"round\"><path stroke=\"none\" d=\"M0 0h24v24H0z\" fill=\"none\" /><path d=\"M22 9l-10 -4l-10 4l10 4l10 -4v6\" /><path d=\"M6 10.6v5.4a6 3 0 0 0 12 0v-5.4\" /></svg>"))
                            }
                            div class="flex flex-col min-w-0" {
                                p class="text-xs uppercase tracking-wider text-slate-400 font-semibold" {
                                    "Niveles Académicos"
                                }
                                p class="text-sm font-semibold text-white mt-0.5" {
                                    (convocatoria.nivel_estudios)
                                }
                            }
                        }
                        div class="flex items-center gap-3.5 p-4 bg-sky-500/10 rounded-2xl border border-sky-500/20" {
                            div class="size-11 rounded-xl bg-sky-500/15 border border-sky-500/25 flex items-center justify-center shrink-0 text-sky-400" {
                                (PreEscaped("<svg xmlns=\"http://www.w3.org/2000/svg\" class=\"size-6\" viewBox=\"0 0 24 24\" fill=\"none\" stroke=\"currentColor\" stroke-width=\"2\" stroke-linecap=\"round\" stroke-linejoin=\"round\"><path stroke=\"none\" d=\"M0 0h24v24H0z\" fill=\"none\" /><path d=\"M9 11a3 3 0 1 0 6 0a3 3 0 0 0 -6 0\" /><path d=\"M17.657 16.657l-4.243 4.243a2 2 0 0 1 -2.827 0l-4.244 -4.243a8 8 0 1 1 11.314 0\" /></svg>"))
                            }
                            div class="flex flex-col min-w-0" {
                                p class="text-xs uppercase tracking-wider text-slate-400 font-semibold" {
                                    "Departamentos"
                                }
                                p class="text-sm font-semibold text-white mt-0.5" {
                                    (convocatoria.departamentos)
                                }
                            }
                        }
                        div class="flex items-center gap-3.5 p-4 bg-emerald-500/10 rounded-2xl border border-emerald-500/20 sm:col-span-2 lg:col-span-1" {
                            div class="size-11 rounded-xl bg-emerald-500/15 border border-emerald-500/25 flex items-center justify-center shrink-0 text-emerald-400" {
                                (PreEscaped("<svg xmlns=\"http://www.w3.org/2000/svg\" class=\"size-6\" viewBox=\"0 0 24 24\" fill=\"none\" stroke=\"currentColor\" stroke-width=\"2\" stroke-linecap=\"round\" stroke-linejoin=\"round\"><path stroke=\"none\" d=\"M0 0h24v24H0z\" fill=\"none\" /><path d=\"M9 12a3 3 0 1 0 6 0a3 3 0 0 0 -6 0\" /><path d=\"M3 8a2 2 0 0 1 2 -2h14a2 2 0 0 1 2 2v8a2 2 0 0 1 -2 2h-14a2 2 0 0 1 -2 -2l0 -8\" /><path d=\"M18 12h.01\" /><path d=\"M6 12h.01\" /></svg>"))
                            }
                            div class="flex flex-col min-w-0" {
                                p class="text-xs uppercase tracking-wider text-slate-400 font-semibold" {
                                    "Subvención"
                                }
                                p class="text-sm font-semibold text-emerald-300 mt-0.5" {
                                    (convocatoria.subvenciones)
                                }
                            }
                        }
                    }
                }
            }

            section class="bg-slate-900/70 backdrop-blur-xl p-5 sm:p-7 md:p-8 rounded-3xl border border-slate-800/80 shadow-lg shadow-black/20" {
                h2 class="text-lg sm:text-xl font-bold text-white flex items-center gap-2.5 mb-5" {
                    span class="w-1 h-5 rounded-full bg-rose-500 shrink-0" {}
                    "Lista de vacantes"
                }
                div class=(format!("flex flex-col gap-4 text-slate-300 text-sm sm:text-base {}", wrapper_class)) {
                    (PreEscaped(convocatoria.texto.unwrap_or_default()))
                }
            }
        }
    )
}
