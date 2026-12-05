use maud::{Markup, html};

pub fn hero() -> Markup {
    html!(
        section class="relative pt-28 pb-10 sm:pb-12 overflow-hidden bg-slate-950" {
            div class="absolute -top-24 -left-24 w-96 h-96 bg-rose-600/10 rounded-full blur-3xl pointer-events-none" { }
            div class="absolute top-1/2 -right-24 w-80 h-80 bg-sky-600/10 rounded-full blur-3xl pointer-events-none" { }

            div class="max-w-7xl mx-auto px-4 sm:px-6 lg:px-8 relative z-10" {
                div class="text-center max-w-3xl mx-auto" {
                    span class="inline-flex items-center gap-1.5 py-1 px-3.5 rounded-full bg-rose-500/10 text-rose-400 text-xs font-semibold uppercase tracking-wider mb-5 border border-rose-500/20" {
                        span class="w-1.5 h-1.5 rounded-full bg-rose-500 animate-pulse" {}
                        "Encuentra tu próxima oportunidad"
                    }

                    h1 class="text-3xl sm:text-5xl md:text-6xl font-extrabold mb-5 leading-tight tracking-tight text-white" {
                        "Prácticas "
                        span class="text-transparent bg-clip-text bg-linear-to-r from-rose-400 via-rose-500 to-pink-500" {
                            "pre y profesionales"
                        }
                        " en todo el Perú"
                    }

                    p class="text-base sm:text-lg md:text-xl text-slate-400 leading-relaxed max-w-2xl mx-auto" {
                        "Explora oportunidades en todo el país. Filtros inteligentes y 100% gratuito para estudiantes, egresados y bachilleres."
                    }
                }
            }
        }
    )
}
