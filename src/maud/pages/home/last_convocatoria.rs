use maud::{Markup, html};

use crate::{
    config::DOMAIN,
    maud::components::convocatoria::convocatoria_min_item::{
        ConvocatoriaMinItem, convocatoria_min_content_item,
    },
};

pub struct LastConvocatoriaProps {
    pub items: Vec<ConvocatoriaMinItem>,
}

pub fn last_convocatoria(props: LastConvocatoriaProps) -> Markup {
    html!(
        section class="py-12 sm:py-16 bg-slate-950 border-t border-slate-900" id="practicas" {
            div class="max-w-7xl mx-auto px-4 sm:px-6 lg:px-8" {
                h2 class="text-2xl sm:text-3xl font-bold text-white tracking-tight flex items-center gap-2.5 mb-8 sm:mb-10" {
                    span class="w-1 h-7 rounded-full bg-rose-500 shrink-0" {}
                    "Convocatorias Recientes"
                }
                div class="grid grid-cols-1 lg:grid-cols-2 gap-4 sm:gap-6" {
                    @for convocatoria in props.items {
                        (convocatoria_min_content_item(convocatoria))
                    }
                }

                div class="mt-10 text-center" {
                    a href=(format!("{}/busqueda", DOMAIN)) class="inline-flex items-center justify-center gap-2 bg-rose-600/15 hover:bg-rose-600 text-rose-300 hover:text-white border border-rose-500/40 hover:border-rose-500 px-8 py-3.5 rounded-xl transition-all font-semibold shadow-lg shadow-black/20" {
                        "Ver todas las practicas"
                    }
                }
            }
        }
    )
}
