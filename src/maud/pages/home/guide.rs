use maud::{Markup, html};

pub fn guide() -> Markup {
    html!(
        section class="py-12 sm:py-16 relative bg-slate-950/90 border-t border-slate-900" {
            div class="max-w-7xl mx-auto px-4 sm:px-6 lg:px-8 text-center" {
                h2 class="text-2xl sm:text-3xl font-bold text-white tracking-tight mb-10 sm:mb-12" {
                    "Consigue tu práctica en "
                    span class="text-rose-500" { "3 pasos" }
                }
                div class="grid grid-cols-1 md:grid-cols-3 gap-5 sm:gap-6 lg:gap-8" {
                    div class="bg-slate-900/60 backdrop-blur-xl p-6 sm:p-8 rounded-3xl border border-slate-800/80 hover:border-rose-500/30 transition-all shadow-lg shadow-black/20 flex flex-col items-center text-center" {
                        div class="size-14 bg-linear-to-br from-rose-500 to-rose-600 rounded-2xl flex items-center justify-center text-2xl font-extrabold text-white mb-5 shadow-lg shadow-rose-600/30 ring-1 ring-white/15" {
                            "1"
                        }
                        h3 class="font-bold text-lg text-white mb-2" {
                            "Encuentra la oferta de practica " a href="/ofertas" class="text-rose-400 hover:text-rose-300 underline underline-offset-4" {
                                "aqui"
                            }
                        }
                        p class="text-slate-400 text-sm sm:text-base leading-relaxed" {
                            "Busca prácticas y revisa bien los requisitos y fechas antes de postular."
                        }
                    }
                    div class="bg-slate-900/60 backdrop-blur-xl p-6 sm:p-8 rounded-3xl border border-slate-800/80 hover:border-rose-500/30 transition-all shadow-lg shadow-black/20 flex flex-col items-center text-center" {
                        div class="size-14 bg-linear-to-br from-rose-500 to-rose-600 rounded-2xl flex items-center justify-center text-2xl font-extrabold text-white mb-5 shadow-lg shadow-rose-600/30 ring-1 ring-white/15" {
                            "2"
                        }
                        h3 class="font-bold text-lg text-white mb-2" {
                            "Postula correctamente"
                        }
                        p class="text-slate-400 text-sm sm:text-base leading-relaxed" {
                            "Lee las bases de la oferta de práctica y envía tu CV según las indicaciones: correo, web o presencial"
                        }
                    }
                    div class="bg-slate-900/60 backdrop-blur-xl p-6 sm:p-8 rounded-3xl border border-slate-800/80 hover:border-rose-500/30 transition-all shadow-lg shadow-black/20 flex flex-col items-center text-center" {
                        div class="size-14 bg-linear-to-br from-rose-500 to-rose-600 rounded-2xl flex items-center justify-center text-2xl font-extrabold text-white mb-5 shadow-lg shadow-rose-600/30 ring-1 ring-white/15" {
                            "3"
                        }
                        h3 class="font-bold text-lg text-white mb-2" {
                            "Espera resultados"
                        }
                        p class="text-slate-400 text-sm sm:text-base leading-relaxed" {
                            "Revisa tu correo y prepárate para entrevistas o evaluaciones, también lo indica las bases."
                        }
                    }
                }
            }
        }
    )
}
