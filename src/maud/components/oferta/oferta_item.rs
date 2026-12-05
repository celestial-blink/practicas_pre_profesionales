use maud::{Markup, html};
use rust_decimal::prelude::ToPrimitive;
use time::{OffsetDateTime, PrimitiveDateTime};

use crate::{
    config::DOMAIN, helpers::t_get_departamento::get_departamento_by_id,
    modules::ofertas::domain::oferta::Oferta,
};

pub struct OfertaItem {
    pub titulo: String,
    pub alias: String,
    pub nombre_org: String,
    pub alias_org: String,
    pub logo_org: String,
    pub modalidad_practicas: i8,
    pub vacantes: i16,
    pub subvencion: rust_decimal::Decimal,
    pub fecha_fin_oferta: PrimitiveDateTime,
    pub formacion: String,
    pub id_region: i8,
    pub distrito: String,
    pub niveles: String,
}

impl From<Oferta> for OfertaItem {
    fn from(oferta: Oferta) -> Self {
        Self {
            titulo: oferta.titulo,
            alias: oferta.alias,
            nombre_org: oferta.nombre_org,
            alias_org: oferta.alias_org,
            logo_org: oferta.logo_org,
            modalidad_practicas: oferta.modalidad_practicas,
            vacantes: oferta.vacantes,
            subvencion: oferta.subvencion,
            fecha_fin_oferta: oferta.fecha_fin_oferta,
            formacion: oferta.formacion,
            id_region: oferta.id_region,
            distrito: oferta.distrito,
            niveles: oferta.niveles,
        }
    }
}

pub fn oferta_item(oferta: OfertaItem) -> Markup {
    let oferta_url = format!("{}/oferta-practicas/{}", DOMAIN, oferta.alias);
    let org_url = format!("{}/organizacion/{}", DOMAIN, oferta.alias_org);
    let image_url = format!(
        "{}/public/images/organizaciones/{}",
        DOMAIN, oferta.logo_org
    );

    let target_region = get_departamento_by_id(oferta.id_region as u32);
    let region_url_element = if target_region.is_some() {
        let region = target_region.unwrap();
        let region_url = format!("{}/oferta-practicas?region={}", DOMAIN, region.id);
        html!(
            a href=(region_url) class="text-blue-400 text-base underline" target="_blank" {
                (region.nombre)
            }
        )
    } else {
        html!("")
    };

    let now = OffsetDateTime::now_utc();
    let its_expired = oferta.fecha_fin_oferta < PrimitiveDateTime::new(now.date(), now.time());

    html!(
        article class="group relative bg-slate-900/70 backdrop-blur-xl p-5 sm:p-6 rounded-2xl border border-slate-800/80 hover:border-rose-500/40 hover:bg-slate-900/90 flex flex-col sm:flex-row gap-4 items-start transition-all duration-200 shadow-md shadow-black/20" {
            @if its_expired {
                div class="inline-flex items-center gap-1.5 w-max bg-rose-500/10 text-rose-400 border border-rose-500/25 px-2.5 py-1 rounded-full text-xs font-semibold z-10 absolute top-4 right-4" {
                    span class="size-1.5 rounded-full bg-rose-500" {}
                    "Expirado"
                }
            } @else {
                div class="inline-flex items-center gap-1.5 w-max bg-emerald-500/10 text-emerald-400 border border-emerald-500/25 px-2.5 py-1 rounded-full text-xs font-semibold z-10 absolute top-4 right-4" {
                    span class="size-1.5 rounded-full bg-emerald-400 animate-pulse" {}
                    "Vigente"
                }
            }
            img src=(image_url) alt=(format!("Logo de {}", oferta.nombre_org)) class="size-14 sm:size-16 object-contain rounded-xl bg-white p-1.5 shrink-0 ring-1 ring-white/15" { }
            div class="flex flex-col grow flex-1 w-full min-w-0" {
                div class="flex flex-col md:flex-row justify-between items-start gap-4" {
                    div class="flex-1 min-w-0 flex flex-col gap-1.5" {
                        p class="pr-24 sm:pr-28" {
                            a href=(org_url) class="text-sky-400 hover:text-sky-300 text-sm sm:text-base font-medium hover:underline" target="_blank" {
                                (oferta.nombre_org)
                            }
                        }
                        h3 class="font-bold text-base sm:text-lg text-white group-hover:text-rose-400 transition-colors leading-snug" {
                            a href=(oferta_url) class="hover:underline" target="_blank" {
                                (oferta.titulo)
                            }
                        }
                        p class="text-sm text-slate-300 leading-relaxed" {
                            span class="font-semibold text-white" { "Formación: " }
                            (oferta.formacion)
                        }
                        p class="text-sm text-slate-300" {
                            span class="font-semibold text-white" { "Para: " }
                            (oferta.niveles)
                        }
                        div class="flex flex-row flex-wrap gap-2 mt-2" {
                            @if oferta.subvencion.to_i32().unwrap_or(0) > 0 {
                                span class="bg-emerald-500/10 text-emerald-300 border border-emerald-500/20 w-max text-xs sm:text-sm font-medium px-2.5 py-1 rounded-full" {
                                    "S/. " (oferta.subvencion)
                                }
                            }
                            span class="bg-purple-500/10 text-purple-300 border border-purple-500/20 w-max text-xs sm:text-sm font-medium px-2.5 py-1 rounded-full" {
                                (oferta.vacantes) " vacante(s)"
                            }
                            @if oferta.modalidad_practicas == 0 {
                                span class="bg-rose-500/10 text-rose-300 border border-rose-500/20 w-max text-xs sm:text-sm font-medium px-2.5 py-1 rounded-full" {
                                    "Pre profesional"
                                }
                            } @else if oferta.modalidad_practicas == 1 {
                                span class="bg-rose-500/10 text-rose-300 border border-rose-500/20 w-max text-xs sm:text-sm font-medium px-2.5 py-1 rounded-full" {
                                    "Profesional"
                                }
                            } @else if oferta.modalidad_practicas == 2 {
                                span class="bg-rose-500/10 text-rose-300 border border-rose-500/20 w-max text-xs sm:text-sm font-medium px-2.5 py-1 rounded-full" {
                                    "Pre y profesional"
                                }
                            }
                            span class="bg-sky-500/10 text-sky-300 border border-sky-500/20 w-max max-w-full text-xs sm:text-sm font-medium px-2.5 py-1 rounded-full" {
                                (oferta.distrito) ", " (region_url_element)
                            }
                        }
                    }
                    div class="w-full md:w-max self-stretch md:self-end shrink-0" {
                        a href=(oferta_url) class="inline-flex items-center justify-center w-full md:w-max bg-rose-600 hover:bg-rose-500 active:bg-rose-700 text-white text-sm sm:text-base px-5 py-2.5 rounded-xl font-semibold shadow-md shadow-rose-600/20 transition-all" {
                            "Ver más"
                        }
                    }
                }
            }
        }
    )
}
