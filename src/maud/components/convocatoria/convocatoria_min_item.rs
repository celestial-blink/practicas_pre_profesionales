use maud::{Markup, html};

use crate::modules::convocatorias::domain::convocatoria::Convocatoria;

pub struct ConvocatoriaMinItem {
    pub title: String,
    pub company: String,
    pub location: String,
    pub url: String,
    pub image: String,
    pub org_url: String,
}

impl From<Convocatoria> for ConvocatoriaMinItem {
    fn from(convocatoria: Convocatoria) -> Self {
        Self {
            title: convocatoria.titulo,
            company: convocatoria.nombre_org,
            location: convocatoria.departamentos,
            url: format!("/convocatorias-practicas/{}", convocatoria.alias),
            image: format!("/public/images/organizaciones/{}", convocatoria.logo_org),
            org_url: format!("/organizacion/{}", convocatoria.alias_org),
        }
    }
}

pub fn convocatoria_min_content_item(convocatoria: ConvocatoriaMinItem) -> Markup {
    html!(
        article class="group bg-slate-900/70 backdrop-blur-xl p-5 sm:p-6 rounded-2xl border border-slate-800/80 hover:border-rose-500/40 hover:bg-slate-900/90 flex flex-col sm:flex-row gap-4 items-start transition-all duration-200 shadow-md shadow-black/20" {
            img src=(convocatoria.image) alt=(format!("Logo de {}", convocatoria.company)) class="size-14 sm:size-16 object-contain rounded-xl bg-white p-1.5 shrink-0 ring-1 ring-white/15" { }
            div class="flex flex-col grow flex-1 w-full min-w-0" {
                div class="flex flex-col sm:flex-row justify-between items-start gap-4" {
                    div class="flex-1 min-w-0 flex flex-col gap-1.5" {
                        h3 class="font-bold text-base sm:text-lg text-white leading-snug group-hover:text-rose-300 transition-colors" {
                            (convocatoria.title)
                        }
                        p class="truncate" {
                            a href=(convocatoria.org_url) class="text-sky-400 hover:text-sky-300 text-sm sm:text-base font-medium hover:underline" target="_blank" {
                                (convocatoria.company)
                            }
                        }
                        span class="inline-flex items-center gap-1.5 bg-sky-500/10 text-sky-300 border border-sky-500/20 w-max max-w-full text-xs sm:text-sm px-2.5 py-1 rounded-full mt-0.5" {
                            svg class="size-3.5 text-sky-400 shrink-0" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" {
                                path stroke="none" d="M0 0h24v24H0z" fill="none" {}
                                path d="M9 11a3 3 0 1 0 6 0a3 3 0 0 0 -6 0" {}
                                path d="M17.657 16.657l-4.243 4.243a2 2 0 0 1 -2.827 0l-4.244 -4.243a8 8 0 1 1 11.314 0" {}
                            }
                            span class="truncate" { (convocatoria.location) }
                        }
                    }
                    div class="self-stretch sm:self-center w-full sm:w-max shrink-0" {
                        a href=(convocatoria.url) class="inline-flex items-center justify-center w-full sm:w-max bg-rose-600 hover:bg-rose-500 active:bg-rose-700 text-white text-sm sm:text-base px-5 py-2.5 rounded-xl font-semibold shadow-md shadow-rose-600/20 transition-all" {
                            "Ver más"
                        }
                    }
                }
            }
        }
    )
}

pub fn convocatoria_min_content_sm_item(convocatoria: ConvocatoriaMinItem) -> Markup {
    html!(
        article class="group bg-slate-900/70 backdrop-blur-xl p-5 rounded-2xl border border-slate-800/80 hover:border-rose-500/35 hover:bg-slate-900/90 flex flex-col gap-4 transition-all duration-200 shadow-md shadow-black/20" {
            div class="flex items-start gap-3.5 w-full" {
                img src=(convocatoria.image) alt=(format!("Logo de {}", convocatoria.company)) class="size-12 sm:size-14 object-contain rounded-xl bg-white p-1.5 shrink-0 ring-1 ring-white/10" { }
                div class="flex-1 min-w-0 flex flex-col gap-1" {
                    h3 class="font-bold text-base leading-snug text-white" {
                        a href=(&convocatoria.url) class="text-white group-hover:text-rose-400 transition-colors" {
                            (convocatoria.title)
                        }
                    }
                    p class="truncate" {
                        a href=(convocatoria.org_url) class="text-sky-400 hover:text-sky-300 text-sm font-medium hover:underline" target="_blank" {
                            (convocatoria.company)
                        }
                    }
                }
            }
            span class="inline-flex items-center gap-1.5 bg-sky-500/10 text-sky-300 border border-sky-500/20 w-max max-w-full text-xs font-medium px-2.5 py-1 rounded-full" {
                svg class="size-3.5 text-sky-400 shrink-0" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" {
                    path stroke="none" d="M0 0h24v24H0z" fill="none" {}
                    path d="M9 11a3 3 0 1 0 6 0a3 3 0 0 0 -6 0" {}
                    path d="M17.657 16.657l-4.243 4.243a2 2 0 0 1 -2.827 0l-4.244 -4.243a8 8 0 1 1 11.314 0" {}
                }
                span class="truncate" { (convocatoria.location) }
            }
            a href=(convocatoria.url) class="inline-flex items-center justify-center w-full text-center bg-rose-500/15 hover:bg-rose-600 text-rose-300 hover:text-white border border-rose-500/30 hover:border-rose-500 transition-all duration-200 text-sm px-4 py-2.5 rounded-xl font-semibold" {
                "Ver más"
            }
        }
    )
}
