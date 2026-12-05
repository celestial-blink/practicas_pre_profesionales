use maud::{Markup, html};

use crate::modules::{
    ofertas::application::dtos::ofertas_filter_params_dto::OfertasFilterParamsDto,
    organizaciones::domain::organizacion::Organizacion,
};

pub struct AsideFiltersProps<'t> {
    pub organizaciones: &'t Vec<Organizacion>,
    pub query_params: &'t OfertasFilterParamsDto,
}

pub fn aside_filters<'t>(props: AsideFiltersProps<'t>) -> Markup {
    let id_region = props.query_params.id_region.unwrap_or(0);
    let value_id_region = if id_region > 0 {
        id_region.to_string()
    } else {
        "".to_string()
    };

    let niveles = if let Some(n) = &props.query_params.niveles {
        n
    } else {
        &vec![]
    };

    let org_selected: Vec<Organizacion> = props
        .organizaciones
        .iter()
        .filter(|&org| {
            props
                .query_params
                .id_organizacion
                .clone()
                .unwrap_or(vec![])
                .contains(&org.id)
        })
        .cloned()
        .collect();

    let remove_filters = OfertasFilterParamsDto {
        search: props.query_params.search.clone(),
        id_region: props.query_params.id_region,
        ..Default::default()
    };

    html!(
        div class="hidden lg:flex flex-col gap-4 bg-slate-900/70 backdrop-blur-xl border border-slate-800/80 p-5 rounded-3xl shadow-xl shadow-black/20" {
            form class="space-y-7" onkeydown="handle_prevent_submit_on_key_enter(event)" {
                input type="hidden" name="search" value=[&props.query_params.search];
                input type="hidden" name="id_region" value=(value_id_region);
                div {
                    h3 class="text-xs font-bold text-slate-300 uppercase tracking-widest mb-3" {
                        "Organización (Máximo 3)"
                    }
                    div class="space-y-2.5" data-id="input_search_customized" {
                        div class="flex items-center flex-wrap gap-2 cursor-pointer group" data-selected="selected_container" onclick="handle_unset_item(event)" {
                            @for org in &org_selected {
                                label class="inline-flex gap-1.5 text-xs items-center bg-rose-500/15 border border-rose-500/30 px-3 py-1 rounded-full text-rose-200 hover:text-white hover:bg-rose-500/25 transition cursor-pointer" {
                                    input type="checkbox" class="hidden" name="id_organizacion" value=(org.id) checked="true";
                                    (org.nombre_comercial)
                                    svg class="size-3.5 shrink-0" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" {
                                        path stroke="none" d="M0 0h24v24H0z" fill="none" { }
                                        path d="M18 6l-12 12" { }
                                        path d="M6 6l12 12" { }
                                    }
                                }
                            }
                        }
                        input
                            type="text"
                            class="w-full bg-slate-950/90 border border-slate-700/70 rounded-xl p-3 text-sm text-slate-100 placeholder:text-slate-500 focus:outline-none focus:ring-2 focus:ring-rose-500/80 focus:border-rose-500/50 transition"
                            placeholder="Buscar organización..."
                            autocomplete="off"
                            oninput="handle_search(event)"
                            onfocus="handle_search_focus(event)";
                        menu
                            class="hidden flex-col gap-1 border border-slate-700/70 rounded-xl p-2 bg-slate-950/95 max-h-56 overflow-y-auto shadow-xl"
                            data-menu="search_list"
                            onclick="handle_set_item(event)"
                            {
                                @for organizacion in props.organizaciones {
                                    li {
                                        button
                                        type="button"
                                        class="flex items-center cursor-pointer text-sm text-slate-300 hover:text-white hover:bg-slate-800/70 rounded-lg transition w-full px-2.5 py-1.5 text-left"
                                        data-id=(organizacion.id)
                                        {
                                            (organizacion.nombre_comercial)
                                        }
                                    }
                                }
                            }
                    }
                }
                div {
                    h3 class="text-xs font-bold text-slate-300 uppercase tracking-widest mb-3" {
                        "Modalidad de prácticas"
                    }
                    div {
                        select
                            class="w-full bg-slate-950/90 border border-slate-700/70 rounded-xl p-3 text-sm text-slate-200 focus:outline-none focus:ring-2 focus:ring-rose-500/80 focus:border-rose-500/50 transition cursor-pointer"
                            name="modalidad_practicas"
                            data-ref="query_params" {
                                option value="" {
                                    "Seleccionar"
                                }
                                option value="0" selected[props.query_params.modalidad_practicas.unwrap_or(-1) == 0] {
                                    "Pre profesionales"
                                }
                                option value="1" selected[props.query_params.modalidad_practicas.unwrap_or(-1) == 1] {
                                    "Profesionales"
                                }
                                option value="2" selected[props.query_params.modalidad_practicas.unwrap_or(-1) == 2] {
                                    "Pre y profesionales"
                                }
                        }
                    }
                }
                div {
                    h3 class="text-xs font-bold text-slate-300 uppercase tracking-widest mb-3" {
                        "Nivel académico"
                    }
                    div class="space-y-2.5" {
                        label class="flex items-center space-x-3 cursor-pointer group" {
                            input
                                type="checkbox"
                                class="w-4 h-4 rounded border-slate-700 bg-slate-950 accent-rose-500 cursor-pointer"
                                name="niveles"
                                value="1"
                                checked[niveles.contains(&1)]
                                data-ref="query_params";
                            span class="text-sm text-slate-300 group-hover:text-white transition" {
                                "Estudiantes técnicos"
                            }
                        }
                        label class="flex items-center space-x-3 cursor-pointer group" {
                            input
                                type="checkbox"
                                class="w-4 h-4 rounded border-slate-700 bg-slate-950 accent-rose-500 cursor-pointer"
                                name="niveles"
                                value="2"
                                checked[niveles.contains(&2)]
                                data-ref="query_params";
                            span class="text-sm text-slate-300 group-hover:text-white transition" {
                                "Egresados técnicos"
                            }
                        }
                        label class="flex items-center space-x-3 cursor-pointer group" {
                            input
                                type="checkbox"
                                class="w-4 h-4 rounded border-slate-700 bg-slate-950 accent-rose-500 cursor-pointer"
                                name="niveles"
                                value="3"
                                checked[niveles.contains(&3)]
                                data-ref="query_params";
                            span class="text-sm text-slate-300 group-hover:text-white transition" {
                                "Estudiantes universitarios"
                            }
                        }
                        label class="flex items-center space-x-3 cursor-pointer group" {
                            input
                                type="checkbox"
                                class="w-4 h-4 rounded border-slate-700 bg-slate-950 accent-rose-500 cursor-pointer"
                                name="niveles"
                                value="4"
                                checked[niveles.contains(&4)]
                                data-ref="query_params";
                            span class="text-sm text-slate-300 group-hover:text-white transition" {
                                "Egresados universitarios"
                            }
                        }
                        label class="flex items-center space-x-3 cursor-pointer group" {
                            input
                                type="checkbox"
                                class="w-4 h-4 rounded border-slate-700 bg-slate-950 accent-rose-500 cursor-pointer"
                                name="niveles"
                                value="5"
                                checked[niveles.contains(&5)]
                                data-ref="query_params";
                            span class="text-sm text-slate-300 group-hover:text-white transition" {
                                "Bachilleres"
                            }
                        }
                    }
                }
                div class="flex flex-col gap-3 pt-2 border-t border-slate-800/80" {
                    a
                    href=(format!("?{}", serde_qs::to_string(&remove_filters).unwrap_or("".to_string())))
                    class="block text-center bg-transparent hover:bg-rose-500/10 text-rose-400 hover:text-rose-300 border border-rose-500/40 font-semibold py-2.5 px-6 rounded-xl transition w-full text-sm"
                        {
                            "Limpiar filtros"
                        }
                    button type="submit" class="bg-rose-600 hover:bg-rose-500 active:bg-rose-700 text-white font-semibold py-2.5 px-6 rounded-xl shadow-md shadow-rose-600/25 transition w-full text-sm cursor-pointer" {
                        "Aplicar filtros"
                    }
                }
            }
        }
        dialog class="lg:hidden! bg-slate-900/95 backdrop-blur-xl text-slate-100 backdrop:bg-black/70 backdrop:backdrop-blur-xs h-max max-h-[85vh] w-full max-w-full m-auto mb-0 rounded-t-3xl border-t border-slate-700/80 shadow-2xl shadow-black/80 p-0 overflow-y-auto" id="aside_filters_mobile" onclick="handle_close_header_dialog(event, 'aside_filters_mobile')" data-evref="handle_close_header_dialog" {
            form class="flex items-center justify-between px-5 py-4 sticky top-0 z-10 bg-slate-900/95 backdrop-blur-md border-b border-slate-800/80" method="dialog" {
                span class="text-sm font-semibold tracking-wider text-slate-200 uppercase" { "Filtros" }
                button type="submit" aria-label="Cerrar filtros" class="inline-flex items-center justify-center rounded-xl bg-slate-800/80 hover:bg-slate-700/80 active:scale-95 p-2 text-slate-300 hover:text-white border border-slate-700/60 transition-all cursor-pointer" onclick="handle_open_dialog('aside_filters_mobile', false)" {
                    svg class="size-5" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" {
                        path stroke="none" d="M0 0h24v24H0z" fill="none" { }
                        path d="M18 6l-12 12" { }
                        path d="M6 6l12 12" { }
                    }
                }
            }
            form class="space-y-6 p-5 pb-7" onkeydown="handle_prevent_submit_on_key_enter(event)" {
                input type="hidden" name="search" value=[&props.query_params.search];
                input type="hidden" name="id_region" value=(value_id_region);
                div {
                    h3 class="text-xs font-bold text-slate-300 uppercase tracking-widest mb-3" {
                        "Organización (Máximo 3)"
                    }
                    div class="space-y-2.5" data-id="input_search_customized" {
                        div class="flex items-center flex-wrap gap-2 cursor-pointer group" data-selected="selected_container" onclick="handle_unset_item(event)" {
                            @for org in &org_selected {
                                label class="inline-flex gap-1.5 text-xs items-center bg-rose-500/15 border border-rose-500/30 px-3 py-1 rounded-full text-rose-200 hover:text-white transition cursor-pointer" {
                                    input type="checkbox" class="hidden" name="id_organizacion" value=(org.id) checked="true";
                                    (org.nombre_comercial)
                                    svg class="size-3.5 shrink-0" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" {
                                        path stroke="none" d="M0 0h24v24H0z" fill="none" { }
                                        path d="M18 6l-12 12" { }
                                        path d="M6 6l12 12" { }
                                    }
                                }
                            }
                        }
                        input
                            type="text"
                            class="w-full bg-slate-950/90 border border-slate-700/70 rounded-xl p-3 text-sm text-slate-100 placeholder:text-slate-500 focus:outline-none focus:ring-2 focus:ring-rose-500/80 transition"
                            placeholder="Buscar organización..."
                            autocomplete="off"
                            oninput="handle_search(event)"
                            onfocus="handle_search_focus(event)";
                        menu
                            class="hidden flex-col gap-1 border border-slate-700/70 rounded-xl p-2 bg-slate-950/95 max-h-52 overflow-y-auto shadow-xl"
                            data-menu="search_list"
                            onclick="handle_set_item(event)"{
                                @for organizacion in props.organizaciones {
                                    li {
                                        button
                                        type="button"
                                        class="flex items-center cursor-pointer text-sm text-slate-300 hover:text-white hover:bg-slate-800/70 rounded-lg transition w-full px-2.5 py-1.5 text-left"
                                        data-id=(organizacion.id)
                                        {
                                            (organizacion.nombre_comercial)
                                        }
                                    }
                                }
                            }
                    }
                }
                div {
                    h3 class="text-xs font-bold text-slate-300 uppercase tracking-widest mb-3" {
                        "Modalidad de prácticas"
                    }
                    div class="space-y-2.5" {
                        label class="flex items-center space-x-3 cursor-pointer group" {
                            input type="checkbox" class="w-4 h-4 rounded border-slate-700 bg-slate-950 accent-rose-500 cursor-pointer" data-ref="query_params";
                            span class="text-sm text-slate-300 group-hover:text-white transition" {
                                "Pre profesionales"
                            }
                        }
                        label class="flex items-center space-x-3 cursor-pointer group" {
                            input type="checkbox" class="w-4 h-4 rounded border-slate-700 bg-slate-950 accent-rose-500 cursor-pointer" data-ref="query_params";
                            span class="text-sm text-slate-300 group-hover:text-white transition" {
                                "Profesionales"
                            }
                        }
                    }
                }
                div {
                    h3 class="text-xs font-bold text-slate-300 uppercase tracking-widest mb-3" {
                        "Nivel académico"
                    }
                    div class="space-y-2.5" {
                        label class="flex items-center space-x-3 cursor-pointer group" {
                            input type="checkbox" class="w-4 h-4 rounded border-slate-700 bg-slate-950 accent-rose-500 cursor-pointer" name="niveles" value="1" checked[niveles.contains(&1)] data-ref="query_params";
                            span class="text-sm text-slate-300 group-hover:text-white transition" {
                                "Estudiantes técnicos"
                            }
                        }
                        label class="flex items-center space-x-3 cursor-pointer group" {
                            input type="checkbox" class="w-4 h-4 rounded border-slate-700 bg-slate-950 accent-rose-500 cursor-pointer" name="niveles" value="2" checked[niveles.contains(&2)] data-ref="query_params";
                            span class="text-sm text-slate-300 group-hover:text-white transition" {
                                "Egresados técnicos"
                            }
                        }
                        label class="flex items-center space-x-3 cursor-pointer group" {
                            input type="checkbox" class="w-4 h-4 rounded border-slate-700 bg-slate-950 accent-rose-500 cursor-pointer" name="niveles" value="3" checked[niveles.contains(&3)] data-ref="query_params";
                            span class="text-sm text-slate-300 group-hover:text-white transition" {
                                "Estudiantes universitarios"
                            }
                        }
                        label class="flex items-center space-x-3 cursor-pointer group" {
                            input type="checkbox" class="w-4 h-4 rounded border-slate-700 bg-slate-950 accent-rose-500 cursor-pointer" name="niveles" value="4" checked[niveles.contains(&4)] data-ref="query_params";
                            span class="text-sm text-slate-300 group-hover:text-white transition" {
                                "Egresados universitarios"
                            }
                        }
                        label class="flex items-center space-x-3 cursor-pointer group" {
                            input type="checkbox" class="w-4 h-4 rounded border-slate-700 bg-slate-950 accent-rose-500 cursor-pointer" name="niveles" value="5" checked[niveles.contains(&5)] data-ref="query_params";
                            span class="text-sm text-slate-300 group-hover:text-white transition" {
                                "Bachilleres"
                            }
                        }
                    }
                }
                div class="flex flex-col gap-3 pt-3 border-t border-slate-800/80" {
                    a
                    href=(format!("?{}", serde_qs::to_string(&remove_filters).unwrap_or("".to_string())))
                    class="block text-center bg-transparent hover:bg-rose-500/10 text-rose-400 border border-rose-500/40 font-semibold py-3 px-6 rounded-xl transition w-full text-sm"
                        {
                            "Limpiar filtros"
                        }
                    button type="submit" class="bg-rose-600 hover:bg-rose-500 active:bg-rose-700 text-white font-semibold py-3 px-6 rounded-xl shadow-lg shadow-rose-600/25 transition w-full text-sm cursor-pointer" {
                        "Aplicar filtros"
                    }
                }
            }
        }
        div class="lg:hidden fixed bottom-5 right-5 z-40" onclick="handle_open_dialog('aside_filters_mobile', true)" {
            button type="button" class="flex items-center gap-2 bg-rose-600 hover:bg-rose-500 active:scale-95 text-white font-semibold py-3 px-5 rounded-full shadow-xl shadow-rose-600/35 ring-1 ring-white/15 transition-all cursor-pointer" {
                svg class="size-5" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"  {
                    path stroke="none" d="M0 0h24v24H0z" fill="none"  { }
                    path d="M4 10a2 2 0 1 0 4 0a2 2 0 0 0 -4 0" { }
                    path d="M6 4v4" { }
                    path d="M6 12v8" { }
                    path d="M10 16a2 2 0 1 0 4 0a2 2 0 0 0 -4 0" { }
                    path d="M12 4v10" { }
                    path d="M12 18v2" { }
                    path d="M16 7a2 2 0 1 0 4 0a2 2 0 0 0 -4 0"  { }
                    path d="M18 4v1" { }
                    path d="M18 9v11" { }
                }
                "Filtros"
            }
        }
    )
}
