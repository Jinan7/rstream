use actix_web::{HttpResponse, web};
use chrono::NaiveDate;
use serde::Deserialize;
use sqlx::PgPool;

use crate::{errors::internal_server_error};

#[derive(Debug, Deserialize)]
pub struct PathInfo {
    id: uuid::Uuid
}

#[derive(serde::Serialize, Debug)]
pub struct Movie {
    pub id: uuid::Uuid,
    pub title: String,
    #[serde(rename = "releaseDate")]
    pub release_date: NaiveDate,
    pub duration: i32,
    pub rating: f64,
    pub directors: Vec<String>,
    pub genres: Vec<String>,
    pub writers: Vec<String>,
    pub stars: Vec<String>,
    pub summary: String,
    #[serde(rename = "portraitUrl")]
    pub portrait_url: String,
    #[serde(rename = "bannerUrl")]
    pub banner_url: String,
    #[serde(rename = "videoUrl")]
    pub video_url: String,
    #[serde(rename = "hlsUrl")]
    pub hls_url: String
}

pub async fn get_one(
    pool: web::Data<PgPool>,
    path: web::Path<PathInfo>
) -> Result<HttpResponse, actix_web::Error> {


    let mut movie = select_one_movie(&pool, path.id)
        .await
        .map_err(internal_server_error)?;

    let genres = select_movie_genre(&pool, path.id)
        .await
        .map_err(internal_server_error)?;

    movie.genres = genres;

    let response = HttpResponse::Ok()
        .json(
            movie
        );

    Ok(response)
}

async fn select_one_movie(
    pool: &PgPool,
    id: uuid::Uuid,
) -> Result<Movie, sqlx::Error> {

    let record = sqlx::query!(

        r#"
            SELECT * FROM MOVIES
            WHERE id = $1
        "#,
        id
    )
    .fetch_one(pool)
    .await?;


    Ok(Movie {
        id: record.id,
        title: record.title,
        release_date: record.release_date,
        duration: record.duration,
        rating: record.rating,
        genres: vec![],
        writers: record.writers,
        directors: record.directors,
        stars: record.stars,
        summary: record.summary,
        portrait_url: record.portrait_url,
        banner_url: record.banner_url,
        video_url: record.video_url,
        hls_url: record.hls_url
    })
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