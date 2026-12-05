use maud::{Markup, html};

pub struct MenuItem {
    pub title: String,
    pub url: String,
    pub is_call_to_action: bool,
    pub target: Option<String>,
    pub sub_menu: Option<Vec<MenuItem>>,
}

pub fn header(list_menu: Vec<MenuItem>) -> Markup {
    html! {
        nav class="fixed top-0 w-full z-50 bg-slate-950/80 backdrop-blur-xl border-b border-slate-800/80 shadow-lg shadow-black/20" {
            div class="max-w-7xl mx-auto px-4 sm:px-6 lg:px-8" {
                div class="flex justify-between h-16 items-center gap-4" {
                    a href="/" class="group flex items-center gap-2.5 shrink-0" {
                        img src="/public/images/favicon.svg" alt="Logo" class="size-9 sm:size-10 transition-transform duration-300 group-hover:scale-105" { }
                        h2 class="text-base sm:text-lg font-semibold tracking-tight text-white" translate="no" {
                            span class="text-rose-500 font-extrabold" { "P" } "rácticas " span class="text-rose-500 font-extrabold" { "P" } "erú Pro"
                        }
                    }
                    div class="hidden md:flex items-center gap-1.5 lg:gap-2 text-sm font-medium" {
                        @for item in &list_menu {
                            @if let Some(sub_menu) = &item.sub_menu {
                                div class="group relative" {
                                    p class="flex items-center gap-1.5 px-3 py-2 rounded-xl text-slate-300 group-hover:text-white group-hover:bg-slate-800/60 transition-all duration-200 cursor-pointer select-none" {
                                        (item.title)
                                        svg class="size-4 text-slate-400 group-hover:text-rose-400 transition-transform duration-200 group-hover:rotate-180" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" {
                                            path stroke="none" d="M0 0h24v24H0z" fill="none" { }
                                            path d="M6 9l6 6l6 -6" { }
                                        }
                                    }

                                    div class="hidden group-hover:block absolute right-0 top-full pt-2 z-50" {
                                        @let dropdown_layout = if sub_menu.len() > 8 {
                                            "grid grid-cols-2 gap-1 w-[380px] lg:w-[440px] max-h-[70vh] overflow-y-auto"
                                        } else {
                                            "flex flex-col gap-1 w-64"
                                        };
                                        ul class=(format!("{} p-2 rounded-2xl bg-slate-900/95 backdrop-blur-xl border border-slate-700/70 shadow-2xl shadow-black/60 ring-1 ring-white/5", dropdown_layout)) {
                                            @for sub_item in sub_menu {
                                                li {
                                                    a class="block px-3 py-2 rounded-xl text-sm text-slate-300 hover:text-rose-300 hover:bg-rose-500/10 transition-colors duration-150" href=(sub_item.url) target=(sub_item.target.clone().unwrap_or("".to_string())) {
                                                        (sub_item.title)
                                                    }
                                                }
                                            }
                                        }
                                    }
                                }
                            } @else {
                                @if item.is_call_to_action {
                                    a class="ml-2 inline-flex items-center justify-center bg-rose-600 hover:bg-rose-500 active:bg-rose-700 text-white font-semibold px-5 py-2 rounded-full shadow-md shadow-rose-600/25 hover:shadow-lg hover:shadow-rose-500/35 ring-1 ring-rose-400/20 transition-all duration-200" href=(item.url) target=(item.target.clone().unwrap_or("".to_string())) {
                                        (item.title)
                                    }
                                } @else {
                                    a class="px-3 py-2 rounded-xl text-slate-300 hover:text-white hover:bg-slate-800/60 transition-all duration-200" href=(item.url) target=(item.target.clone().unwrap_or("".to_string())) {
                                        (item.title)
                                    }
                                }
                            }
                        }
                    }

                    div class="block md:hidden" {
                        button type="button" aria-label="Abrir menú" class="inline-flex items-center justify-center rounded-xl bg-slate-800/80 hover:bg-slate-700/80 active:scale-95 p-2.5 text-slate-200 hover:text-white border border-slate-700/70 shadow-sm transition-all duration-200 cursor-pointer" onclick="handle_open_dialog('menu-header', true)" {
                            svg xmlns="http://www.w3.org/2000/svg"
                            class="size-5"
                            fill="none"
                            viewBox="0 0 24 24"
                            stroke="currentColor"
                            stroke-width="2" {
                                path
                                    stroke-linecap="round"
                                    stroke-linejoin="round"
                                    d="M4 6h16M4 12h16M4 18h16";
                            }
                        }
                    }
                }
            }
        }

        dialog class="md:hidden! bg-slate-900/95 backdrop-blur-xl text-slate-100 backdrop:bg-black/70 backdrop:backdrop-blur-xs h-max max-h-[85vh] w-full max-w-full m-auto mb-0 rounded-t-3xl border-t border-slate-700/80 shadow-2xl shadow-black/80 p-0 overflow-y-auto" id="menu-header" onclick="handle_close_header_dialog(event, 'menu-header')" data-evref="handle_close_header_dialog" {
            form class="flex items-center justify-between px-5 py-4 sticky top-0 z-10 bg-slate-900/95 backdrop-blur-md border-b border-slate-800/80" method="dialog" {
                div class="flex items-center gap-2.5" {
                    img src="/public/images/favicon.svg" alt="Logo" class="size-7" { }
                    span class="text-sm font-semibold tracking-wider text-slate-200 uppercase" { "Menú" }
                }
                button type="submit" aria-label="Cerrar menú" class="inline-flex items-center justify-center rounded-xl bg-slate-800/80 hover:bg-slate-700/80 active:scale-95 p-2 text-slate-300 hover:text-white border border-slate-700/60 transition-all cursor-pointer" onclick="handle_open_dialog('menu-header', false)" {
                    svg class="size-5" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" {
                        path stroke="none" d="M0 0h24v24H0z" fill="none" { }
                        path d="M18 6l-12 12" { }
                        path d="M6 6l12 12" { }
                    }
                }
            }

            nav class="p-4 pb-6" {
                ul class="flex flex-col gap-2.5 text-base" {
                    @for item in &list_menu {
                        @if let Some(sub_menu) = &item.sub_menu {
                            li {
                                details class="group rounded-2xl bg-slate-800/40 border border-slate-800/80 open:bg-slate-800/60 open:border-slate-700/80 transition-colors overflow-hidden" {
                                    summary class="list-none [&::-webkit-details-marker]:hidden flex items-center justify-between w-full px-4 py-3.5 text-slate-100 font-medium cursor-pointer select-none hover:bg-slate-800/60 transition-colors" {
                                        span { (item.title) }
                                        svg class="size-5 text-slate-400 group-open:text-rose-400 group-open:rotate-180 transition-transform duration-200" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" {
                                            path stroke="none" d="M0 0h24v24H0z" fill="none" { }
                                            path d="M6 9l6 6l6 -6" { }
                                        }
                                    }

                                    @let mobile_list_layout = if sub_menu.len() > 8 {
                                        "grid grid-cols-2 gap-1.5 px-3 pb-3 pt-1 max-h-60 overflow-y-auto"
                                    } else {
                                        "flex flex-col gap-1 px-3 pb-3 pt-1"
                                    };
                                    ul class=(mobile_list_layout) {
                                        @for sub_item in sub_menu {
                                            li {
                                                a class="block px-3 py-2.5 rounded-xl text-sm text-slate-300 hover:text-white active:bg-rose-500/20 hover:bg-slate-700/60 transition-colors" href=(sub_item.url) target=(sub_item.target.clone().unwrap_or("".to_string())) {
                                                    (sub_item.title)
                                                }
                                            }
                                        }
                                    }
                                }
                            }
                        } @else {
                            @if item.is_call_to_action {
                                li class="pt-2" {
                                    a class="flex items-center justify-center w-full bg-rose-600 hover:bg-rose-500 active:bg-rose-700 text-white font-semibold px-5 py-3.5 rounded-xl shadow-lg shadow-rose-600/25 transition-all" href=(item.url) target=(item.target.clone().unwrap_or("".to_string())) {
                                        (item.title)
                                    }
                                }
                            } @else {
                                li {
                                    a class="flex items-center justify-between w-full px-4 py-3.5 rounded-2xl bg-slate-800/40 border border-slate-800/80 text-slate-100 hover:text-white hover:bg-slate-800/80 font-medium transition-colors" href=(item.url) target=(item.target.clone().unwrap_or("".to_string())) {
                                        span { (item.title) }
                                        svg class="size-4 text-slate-400" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" {
                                            path stroke="none" d="M0 0h24v24H0z" fill="none" { }
                                            path d="M9 6l6 6l-6 6" { }
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
    }
}
