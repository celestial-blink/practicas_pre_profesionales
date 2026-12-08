use std::collections::HashMap;

pub fn meta() -> HashMap<String, String> {
    HashMap::from([
        // General
        (
            "description".to_owned(),
            "Busca prácticas pre profesionales y profesionales en entidades del sector público. Contabilidad, Sistemas, Derecho, Ingeniería, y más: consulta convocatorias vigentes por carrera profesional.".to_owned(),
        ),
        (
            "keywords".to_owned(),
            "prácticas por carrera profesional, prácticas sector público Perú, convocatorias del gobierno, prácticas derecho, prácticas contabilidad, prácticas ingneneria, prácticas sistemas, prácticas comunicación, prácticas administracion".to_owned(),
        ),
        ("robots".to_owned(), "index, follow".to_owned()),
        ("author".to_owned(), "Practicasperupro".to_owned()),
        // ("canonical".to_owned(), "https://www.practicasperupro.com/carrera".to_owned()),
        // Open Graph
        ("og:type".to_owned(), "website".to_owned()),
        ("og:site_name".to_owned(), "Prácticas Pre y Profesionales Perú".to_owned()),
        (
            "og:description".to_owned(),
            "prácticas por carrera profesional, prácticas sector público Perú, convocatorias del gobierno, prácticas derecho, prácticas contabilidad, prácticas ingneneria, prácticas sistemas, prácticas comunicación, prácticas administracion".to_owned(),
        ),
        ("og:url".to_owned(), "https://www.practicasperupro.com".to_owned()),
        (
            "og:image".to_owned(),
            "https://www.practicasperupro.com/images/practicas-pre-profesionales-peru.jpg".to_owned(),
        ),
        ("og:locale".to_owned(), "es_PE".to_owned()),
        // Fb
        ("fb:app_id".to_owned(), "".to_owned()),
    ])
}
