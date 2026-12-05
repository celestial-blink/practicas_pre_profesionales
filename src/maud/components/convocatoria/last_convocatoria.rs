use maud::{Markup, html};

use crate::maud::components::convocatoria::convocatoria_min_item::{
    ConvocatoriaMinItem, convocatoria_min_content_sm_item,
};

pub fn last_convocatoria_view(convocatorias: Vec<ConvocatoriaMinItem>) -> Markup {
    if convocatorias.is_empty() {
        return html!();
    }
    html!(
        section {
            div {
                h2 class="text-lg sm:text-xl font-bold text-white tracking-tight flex items-center gap-2.5 mb-5" {
                    span class="w-1 h-5 rounded-full bg-rose-500" {}
                    "Últimas convocatorias"
                }
                div class="flex flex-col gap-4" {
                    @for convocatoria in convocatorias {
                        (convocatoria_min_content_sm_item(convocatoria))
                    }
                }
            }
        }
    )
}
