use maud::html;

use crate::modules::ofertas::application::dtos::ofertas_filter_params_dto::OfertasFilterParamsDto;

pub struct TopSearchProps<'t> {
    pub query_params: &'t OfertasFilterParamsDto,
}

pub fn top_search(props: TopSearchProps) -> maud::Markup {
    html! {
        form class="bg-slate-900/75 backdrop-blur-xl border border-slate-800/80 p-3.5 sm:p-4 rounded-2xl shadow-xl shadow-black/25 flex flex-col lg:flex-row gap-3 sm:gap-4" onkeydown="handle_prevent_submit_on_key_enter(event)" {
            div class="grow relative" {
                svg class="absolute left-3.5 top-1/2 -translate-y-1/2 text-slate-500 w-5 h-5 pointer-events-none" width="24" height="24" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" {
                    path stroke="none" d="M0 0h24v24H0z" fill="none" { }
                    path d="M3 10a7 7 0 1 0 14 0a7 7 0 1 0 -14 0" { }
                    path d="M21 21l-6 -6" { }
                }
                input
                    type="search"
                    class="w-full bg-slate-950/90 border border-slate-700/70 rounded-xl py-3 pl-11 pr-4 text-slate-100 placeholder:text-slate-500 focus:outline-none focus:ring-2 focus:ring-rose-500/80 focus:border-rose-500/50 transition"
                    name="search"
                    id="search"
                    value=[&props.query_params.search]
                    data-ref="query_params"
                    placeholder="Palabras clave (ej. Backend, Finanzas...)";
            }
            button type="submit" class="bg-rose-600 hover:bg-rose-500 active:bg-rose-700 text-white font-semibold py-3 px-8 rounded-xl shadow-md shadow-rose-600/25 transition-all cursor-pointer shrink-0" {
                "Buscar"
            }
        }
    }
}
