use std::collections::HashMap;

pub fn meta() -> HashMap<&'static str, &'static str> {
    HashMap::from([
        // General
        (
            "description",
            "Busca prácticas pre profesionales y profesionales por carrera profesional.",
        ),
        (
            "keywords",
            "prácticas pre y profesionales, pasantías, prácticas profesionales, prácticas pre profesionales, pasantías Perú, prácticas profesionales Perú, prácticas pre profesionales Perú, pasantías en el Perú, prácticas profesionales en el Perú, prácticas pre profesionales en el Perú, economía, administración, contabilidad, derecho, ing. de sistemas, ing. industrial, psicología, recursos humanos, marketing, comunicación, ing. electrónica, ing. civil, nutrición, ingeniería, enfermería, arquitectura, odontología, turismo, biología, ingeniería mecánica, ingeniería eléctrica, laboratorio clínico",
        ),
        ("robots", "index, follow"),
        ("author", "Practicasperupro"),
        ("canonical", "https://www.practicasperupro.com"),
        // Open Graph
        ("og:type", "website"),
        ("og:site_name", "Prácticas Pre y Profesionales Perú"),
        (
            "og:description",
            "prácticas pre y profesionales, pasantías, prácticas profesionales, prácticas pre profesionales, pasantías Perú, prácticas profesionales Perú, prácticas pre profesionales Perú, pasantías en el Perú, prácticas profesionales en el Perú, prácticas pre profesionales en el Perú, economía, administración, contabilidad, derecho, ing. de sistemas, ing. industrial, psicología, recursos humanos, marketing, comunicación, ing. electrónica, ing. civil, nutrición, ingeniería, enfermería, arquitectura, odontología, turismo, biología, ingeniería mecánica, ingeniería eléctrica, laboratorio clínico",
        ),
        ("og:url", "https://www.practicasperupro.com"),
        (
            "og:image",
            "https://www.practicasperupro.com/images/practicas-pre-profesionales-peru.jpg",
        ),
        ("og:locale", "es_PE"),
        // Fb
        ("fb:app_id", ""),
    ])
}
