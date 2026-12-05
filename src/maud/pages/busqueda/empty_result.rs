use maud::html;

pub fn empty_result() -> maud::Markup {
    html! {
        div class="bg-slate-900/60 backdrop-blur-xl border border-slate-800/80 rounded-3xl flex flex-col items-center justify-center text-center p-8 sm:p-12 shadow-lg shadow-black/20" {
            div class="relative mb-5" {
                div class="absolute inset-0 bg-rose-500/15 rounded-full blur-xl scale-125 pointer-events-none" { }
                div class="relative size-16 bg-linear-to-b from-slate-800 to-slate-900 border border-slate-700/70 rounded-2xl flex items-center justify-center text-rose-400 shadow-lg" {
                    svg xmlns="http://www.w3.org/2000/svg" class="size-7" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" {
                        path stroke="none" d="M0 0h24v24H0z" fill="none" { }
                        path d="M5.039 5.062a7 7 0 0 0 9.91 9.89m1.584 -2.434a7 7 0 0 0 -9.038 -9.057" { }
                        path d="M3 3l18 18" { }
                    }
                }
            }
            h3 class="text-lg sm:text-xl font-bold text-white mb-2" {
                "No encontramos coincidencias"
            }
            p class="text-sm sm:text-base text-slate-400 max-w-lg mb-3 leading-relaxed" {
                "Intenta cambiar los términos de búsqueda, remover filtros activos o verificar que no haya errores ortográficos."
            }
            p class="text-sm sm:text-base text-slate-400 max-w-lg leading-relaxed" {
                "Pero puedes revisar convocatorias pasadas para que vayas preparando tu postulación en futuras oportunidades. 👇"
            }
        }
    }
}
