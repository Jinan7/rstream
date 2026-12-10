use actix_web::{HttpResponse, web};
use serde::Deserialize;
use sqlx::PgPool;

use crate::errors::internal_server_error;

#[derive(Debug, Deserialize)]
pub struct PathInfo {
    id: uuid::Uuid
}
pub async fn get_genres(
    pool: web::Data<PgPool>,
    path: web::Path<PathInfo>
) -> Result<HttpResponse, actix_web::Error> {

    let genres = select_movie_genre(&pool, path.id)
        .await
        .map_err(internal_server_error)?;

    let response = HttpResponse::Ok().json(
        genres
    );

    Ok(response)
}

async fn select_movie_genre(
    pool: &PgPool,
    id: uuid::Uuid
) -> Result<Vec<String>, sqlx::Error> {

    let record = sqlx::query!(
        r#"

            SELECT 
                genre
            FROM movies 
            JOIN movie_genre_relation ON movies.id = movie_genre_relation.movie_id
            JOIN genres ON movie_genre_relation.genre_id = genres.id
            WHERE movies.id = $1
        "#,
        id
    )
    .fetch_all(pool)
    .await?;

    let genres = record
        .into_iter()
        .map(|r| {
            r.genre
        })
        .collect::<Vec<String>>();

    Ok(genres)
}