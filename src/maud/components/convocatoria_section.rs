use maud::{Markup, html};

pub fn convocatoria_section(children: Markup, title: &str) -> Markup {
    html! {
        section class="flex flex-col gap-2 bg-dark-card border border-slate-800/80 h-full p-5 sm:p-8 rounded-2xl relative overflow-hidden shadow-xl shadow-black/25" {
            div class="w-full h-64 bg-grid-dark-fade absolute top-0 left-0 opacity-70 z-0 pointer-events-none" {}
            h2 class="text-2xl sm:text-3xl font-bold text-white sticky top-0 z-10 py-5 backdrop-blur-md" id="ultimas_covocatorias" {
                (title)
            }
            (children)
        }
    }
}
