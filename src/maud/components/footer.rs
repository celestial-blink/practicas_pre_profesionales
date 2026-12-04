use maud::{Markup, html};

pub fn footer() -> Markup {
    html! {
        footer class="bg-dark-card rounded-xl flex flex-col gap-4 p-8" {
            ul class="flex flex-wrap gap-2 justify-center" {
                li {
                    a href=(format!("{}/politicas-privacidad", crate::config::DOMAIN)) class="text-white block p-2 rounded-md hover:text-rose-500 transition-colors duration-300" {
                        "Politicas de Privacidad"
                    }
                }
                li {
                    a href=(format!("{}/terminos-condiciones", crate::config::DOMAIN)) class="text-white block p-2 rounded-md hover:text-rose-500 transition-colors duration-300" {
                        "Terminos y Condiciones"
                    }
                }
                li {
                    a href="#" class="text-white block p-2 rounded-md hover:text-rose-500 transition-colors duration-300" {
                        "Contacto"
                    }
                }
                li {
                    a href=(format!("{}/departamentos", crate::config::DOMAIN)) class="text-white block p-2 rounded-md hover:text-rose-500 transition-colors duration-300" {
                        "Departamentos"
                    }
                }
                li {
                    a href=(format!("{}/organizaciones", crate::config::DOMAIN)) class="text-white block p-2 rounded-md hover:text-rose-500 transition-colors duration-300" {
                        "Organizaciones"
                    }
                }
            }
            p class="text-slate-300 text-center text-xs" {
                "© 2026 Prácticas Perú Pro. Todos los derechos reservados."
            }
        }
    }
}
