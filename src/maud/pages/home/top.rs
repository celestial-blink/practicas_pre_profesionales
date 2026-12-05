use maud::{Markup, html};

pub struct TopItem {
    pub title: String,
    pub total: u16,
    pub icon: Markup,
}
pub struct TopProps {
    pub items: Vec<TopItem>,
    pub title: &'static str,
    pub description: &'static str,
    pub link: &'static str,
    pub link_text: &'static str,
}

pub fn top(props: TopProps) -> Markup {
    html!(
        section class="py-12 sm:py-16 bg-slate-950" {
            div class="max-w-7xl mx-auto px-4 sm:px-6 lg:px-8" {
                div class="flex flex-col sm:flex-row sm:justify-between sm:items-end gap-4 mb-8 sm:mb-10" {
                    div {
                        h2 class="text-2xl sm:text-3xl font-bold text-white tracking-tight flex items-center gap-2.5 mb-2" {
                            span class="w-1 h-6 rounded-full bg-rose-500 shrink-0" {}
                            (props.title)
                        }
                        p class="text-sm sm:text-base text-slate-400" {
                            (props.description)
                        }
                    }
                    a href=(props.link) class="inline-flex items-center gap-1.5 text-sky-400 hover:text-sky-300 font-semibold text-sm sm:text-base transition-colors shrink-0" {
                        (props.link_text)
                    }
                }

                div class="grid grid-cols-1 sm:grid-cols-2 md:grid-cols-3 gap-4 sm:gap-5" {
                    @for item in &props.items {
                        div class="bg-slate-900/70 backdrop-blur-xl p-6 rounded-2xl border border-slate-800/80 hover:border-rose-500/40 hover:-translate-y-1 hover:bg-slate-900/90 text-center transition-all duration-300 shadow-lg shadow-black/20 group" {
                            div class="bg-rose-500/10 border border-rose-500/20 text-rose-400 w-12 h-12 rounded-xl flex items-center justify-center mx-auto mb-4 group-hover:bg-rose-500/20 group-hover:scale-105 transition-all" {
                                (item.icon)
                            }
                            h3 class="font-bold text-base sm:text-lg text-white group-hover:text-rose-300 transition-colors" {
                                (item.title)
                            }
                            p class="text-sm text-slate-400 mt-1" {
                                (item.total) " prácticas"
                            }
                        }
                    }
                }
            }
        }
    )
}
