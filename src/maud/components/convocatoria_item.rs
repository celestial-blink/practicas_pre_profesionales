use maud::{Markup, html};
use time::PrimitiveDateTime;

use crate::helpers::t_date_es::{TDate, format_date_human_es};

#[derive(Clone)]
pub struct ConvocatoriaItem {
    pub titulo: String,
    pub alias: String,
    pub alias_org: String,
    pub nombre_org: String,
    pub logo_org: String,
    pub fin_convocatoria: PrimitiveDateTime,
    pub formacion: String,
    pub departamentos: String,
}

pub fn convocatoria_item(prop: ConvocatoriaItem, key: usize) -> Markup {
    let url = format!("/oferta-practicas/{}", prop.alias);

    html! {
        article class="bg-slate-900/70 backdrop-blur-xl rounded-3xl border border-slate-800/80 hover:border-rose-500/40 p-5 sm:p-7 grid grid-cols-1 md:grid-cols-[64px_1fr] gap-4 z-0 transition-all shadow-md shadow-black/20" id={(format!("convocatoria_{}", key))} {
            div class="col-span-1" {
                img src=(format!("/public/images/organizaciones/{}", prop.logo_org)) alt=(prop.nombre_org) class="size-16 p-1.5 rounded-xl bg-white object-contain ring-1 ring-white/15";
            }
            div class="col-span-1 md:col-span-2 md:col-start-2 flex flex-col gap-1.5" {
                p class="text-sm sm:text-base font-bold" {
                    a href=(format!("/organizacion/{}", prop.alias_org)) class="text-sky-400 hover:text-sky-300 hover:underline" target="_blank" {
                        (prop.nombre_org)
                    }
                }
                h3 class="text-base sm:text-lg font-bold my-0.5" {
                    a href=(&url) class="text-white hover:text-rose-400 hover:underline transition-colors" target="_blank" {
                        (prop.titulo)
                    }
                }
                p class="text-sm text-slate-300" {
                    span class="font-semibold text-white" { "Formación: " } (prop.formacion)
                }
                p class="text-sm text-slate-300" {
                    span class="font-semibold text-white" { "Lugar: " } (prop.departamentos)
                }
                p class="text-sm text-slate-300" {
                    span class="font-semibold text-white" { "Fecha de finalización: " } (format_date_human_es(&TDate::PrimitiveDateTime(prop.fin_convocatoria)))
                }
            }
            div class="col-span-1 md:col-span-2 md:col-start-2 mt-1" {
                a href=(url) class="inline-flex items-center justify-center text-white text-sm font-semibold bg-rose-600 hover:bg-rose-500 px-6 py-2.5 rounded-xl shadow-md shadow-rose-600/20 transition-all w-full sm:w-max" target="_blank" {
                    "Ver completo"
                }
            }
        }
    }
}
