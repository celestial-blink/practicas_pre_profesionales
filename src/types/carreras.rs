#[derive(serde::Deserialize, Clone)]
pub struct Carreras {
    pub id: u8,
    pub nombre: String,
    pub alias: String,
    pub clave_busq_bd: String,
    pub terminos_busqueda: String,
    pub publicar: u8,
}
