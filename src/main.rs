mod config;
mod data;
mod general_types;
mod helpers;
mod macros;
mod maud;
mod middleware;
mod modules;
mod t_logs;
mod types;

use std::sync::RwLock;

use crate::general_types::CacheState;
use crate::general_types::State;
use crate::middleware::api_auth_middleware::api_auth_middleware;
use crate::modules::convocatorias::presentation::router as convocatoria_router;
use crate::modules::ofertas::presentation::router as oferta_router;
use crate::modules::organizaciones::application::find_all::FindAll;
use crate::modules::organizaciones::infrastructure::mariadb_query_repository::MariadbQueryRepository;
use crate::modules::organizaciones::presentation::router as organizacion_router;

use actix_multipart::form::tempfile::TempFileConfig;
use actix_web::HttpResponse;
use actix_web::{App, HttpServer, middleware::from_fn, web};
use dotenvy::dotenv;
use sqlx::MySqlPool;

use tracing_actix_web::TracingLogger;

#[actix_web::get("/health")]
async fn health_check() -> impl actix_web::Responder {
    HttpResponse::Ok().body("Ok")
}

#[actix_web::main]
async fn main() -> std::io::Result<()> {
    dotenv().ok();

    let port = std::env::var("PORT").unwrap_or("8083".to_owned());
    let database_url = std::env::var("DATABASE_URL").expect("DATABASE_URL must be set");

    let _ = t_logs::init();

    tracing::info!("🚀 Servidor iniciando en http://127.0.0.1:{}", port);

    let pool = match MySqlPool::connect(&database_url).await {
        Ok(pool) => {
            tracing::info!("Conexión a base de datos exitosa");
            pool
        }
        Err(e) => {
            tracing::error!("Error conectando a la base de datos: {}", e);
            return Ok(());
        }
    };

    // carga datos de organizaciones solo una vez por ejecucion
    let infrastructure = MariadbQueryRepository;
    let get_all_organizaciones = FindAll::new(infrastructure);
    let organizaciones = get_all_organizaciones
        .execute(&pool)
        .await
        .expect("Error al obtener organizaciones");

    let temp_dir = std::env::var("TEMP_DIR").expect("TEMP_DIR must be set");
    let storage_dir = std::env::var("STORAGE_DIR").expect("STORAGE_DIR must be set");

    let state = State {
        db: pool.clone(),
        cache: CacheState { organizaciones },
    };

    let general_state = web::Data::new(RwLock::new(state));

    let _ = HttpServer::new(move || {
        App::new()
            .service(
                actix_files::Files::new("/public", &storage_dir)
                    // .show_files_listing()
                    .use_last_modified(true),
            )
            .wrap(TracingLogger::default())
            .service(health_check)
            .route("/", web::get().to(maud::pages::home::index::home_index))
            .route("/convocatorias-practicas/{alias}", web::get().to(maud::pages::convocatorias_practicas::index::convocatorias_practicas))
            .route("/oferta-practicas/{alias}", web::get().to(maud::pages::oferta_practicas::index::oferta_practicas))
            .route("/departamentos", web::get().to(maud::pages::departamentos::index::departamentos_view))
            .route("/organizaciones", web::get().to(maud::pages::organizaciones::index::organizaciones_view))
            .route("/busqueda", web::get().to(maud::pages::busqueda::index::busqueda_view))
            .route("/terminos-condiciones", web::get().to(maud::pages::terminos_condiciones::index::terminos_condiciones))
            .route("/politicas-privacidad", web::get().to(maud::pages::politicas_privacidad::index::politicas_privacidad))
            .route("/departamento/{alias}", web::get().to(maud::pages::departamento::index::departamento_view))
            .route("/formacion/{alias}", web::get().to(maud::pages::formacion::index::formacion_view))
            .route("/organizacion/{alias}", web::get().to(maud::pages::organizacion::index::organizacion_view))
            .route("/carreras", web::get().to(maud::pages::carreras::index::carreras_view))
            .default_service(web::route().to(maud::pages::not_found::index::not_found_view))
            .app_data(general_state.clone())
            .app_data(TempFileConfig::default().directory(&temp_dir))
            .service(
                web::scope("/api/v1")
                    .wrap(from_fn(api_auth_middleware))
                    .route("/validate-auth", web::get().to(|| async { "Is valid" }))
                    .service(
                        web::scope("/pre-ofertas")
                            .route("/insert-many", web::post().to(modules::pre_ofertas::presentation::router::insert_many::insert_many))
                            .route("/search", web::get().to(modules::pre_ofertas::presentation::router::find_by_search::find_by_search))
                            .route("/", web::post().to(modules::pre_ofertas::presentation::router::create::create))
                            .route("/{id}", web::put().to(modules::pre_ofertas::presentation::router::update::update))
                            .route("/{id}", web::get().to(modules::pre_ofertas::presentation::router::find_by_id::find_by_id))
                    )
                    .service(
                        web::scope("/organizaciones")
                            .route("/search", web::get().to(organizacion_router::find_by_search::find_by_search))
                            .route("/", web::post().to(organizacion_router::create::create))
                            .route("/{id}", web::put().to(organizacion_router::update::update))
                            .route("/{id}", web::get().to(organizacion_router::find_by_id::find_by_id))
                            .route("/ruc/{ruc}", web::get().to(organizacion_router::find_by_ruc::find_by_ruc))
                    )
                    .service(
                        web::scope("/ofertas")
                            .route("/search", web::get().to(oferta_router::find_by_search::find_by_search))
                            .route("/", web::post().to(oferta_router::create::create))
                            .route("/{id}", web::put().to(oferta_router::update::update))
                            .route("/{id}", web::get().to(oferta_router::find_by_id::find_by_id))
                            .route("/{id}/niveles", web::get().to(oferta_router::find_by_id_with_niveles::find_by_id_with_niveles))
                            .route("/convocatoria/{id}", web::get().to(oferta_router::get_all_by_id_convocatoria::get_all_by_id_convocatoria)) // resumen
                    )
                    .service(
                        web::scope("/convocatorias")
                            .route("/search", web::get().to(convocatoria_router::find_by_search::find_by_search))
                            .route("/search-list", web::get().to(convocatoria_router::find_by_search_for_list::find_by_search_for_list))
                            .route("/{id}/search-list", web::get().to(convocatoria_router::find_by_id_for_list::find_by_id_for_list))
                            .route("/", web::post().to(convocatoria_router::create::create))
                            .route("/{id}", web::put().to(convocatoria_router::update::update))
                            .route("/{id}", web::get().to(convocatoria_router::find_by_id::find_by_id))
                    )
            )
    })
    .bind(("127.0.0.1", port.parse().unwrap()))?
    .run()
    .await;

    Ok(())
}
