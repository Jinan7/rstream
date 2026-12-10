use actix_web::{HttpResponse, web};
use chrono::NaiveDate;
use serde::Serialize;
use sqlx::{PgPool};

use crate::errors::internal_server_error;



#[derive(serde::Serialize, Debug)]
pub struct Movie {
    pub id: uuid::Uuid,
    pub title: String,
    #[serde(rename = "releaseDate")]
    pub release_date: NaiveDate,
    pub duration: i32,
    pub rating: f64,
    pub directors: Vec<String>,
    pub writers: Vec<String>,
    pub stars: Vec<String>,
    pub summary: String,
    #[serde(rename = "portraitUrl")]
    pub portrait_url: String,
    #[serde(rename = "bannerUrl")]
    pub banner_url: String
}

#[derive(Serialize)]
pub struct ResponsePayload {
    movies: Vec<Movie>
}
    
#[derive(Debug, serde::Deserialize)]
pub struct QueryInfo {
    pub genre: Option<String>,
    pub category: Option<String>,
    pub limit: Option<i64>,
}

#[tracing::instrument(
    name="GETTING MOVIES"
    skip(pool)
)]
pub async fn get(
    pool: web::Data<PgPool>,
    query: web::Query<QueryInfo>
) -> Result<HttpResponse, actix_web::Error> {


    let genre = match query.genre {

        Some (ref x) => {
            let genre_id = get_genre_id(&pool, x)
                .await
                .map_err(internal_server_error)?;
            Some(genre_id)
        }

        None => None
    };

    let order_by = match query.category {
        Some(ref x) if x == "new" => {
            Some("release_date")
        }
        Some(ref x) if x == "popular" => {    
                Some("rating")    
        }
        _ => None
    };
    
    let movies = match genre {

        Some(g) => {
            select_movies(&pool, query.0, g, order_by)
                .await
                .map_err(internal_server_error)?
        }
        None => {
            select_all_movies(&pool, query.0, order_by)
                .await
                .map_err(internal_server_error)?
        }
    };
        

    let response = HttpResponse::Ok()
        .json(ResponsePayload {
            movies
        });
    Ok(response)
}

#[tracing::instrument(
    name="SELECTING ALL MOVIES"
    skip(pool)
)]
async fn select_all_movies(
    pool: &PgPool,
    query: QueryInfo,
    order_by: Option<&str>,
) -> Result<Vec<Movie>, sqlx::Error> {

    let records = sqlx::query!(
        r#"
            SELECT 
                movies.id,
                title,
                duration,
                release_date,
                directors,
                writers,
                stars,
                rating,
                portrait_url,
                banner_url,
                summary
            FROM movies
            ORDER BY 
                CASE WHEN $1 = 'release_date' THEN release_date END DESC,
                CASE WHEN $1 = 'rating' THEN rating END DESC
            LIMIT $2
        "#,
        order_by,
        query.limit
    )
    .fetch_all(pool)
    .await?;
    
    

    let movies = records
        .into_iter()
        .map(|r| {
            
            Movie {
                id: r.id,
                title: r.title,
                duration: r.duration,
                release_date: r.release_date,
                directors: r.directors,
                writers: r.writers,
                stars: r.stars,
                rating: r.rating,
                portrait_url: r.portrait_url,
                banner_url: r.banner_url,
                summary: r.summary
            }
        })
        .collect::<Vec<Movie>>();

    Ok(movies)
}

#[tracing::instrument(
    name="SELECTING MOVIES"
    skip(pool)
)]
async fn select_movies(
    pool: &PgPool,
    query: QueryInfo,
    genre: uuid::Uuid,
    order_by: Option<&str>,
) -> Result<Vec<Movie>, anyhow::Error> {


    let records = sqlx::query!(
        r#"
            SELECT 
                movies.id,
                movies.title,
                movies.duration,
                movies.release_date,
                movies.directors,
                movies.writers,
                movies.stars,
                movies.rating,
                movies.portrait_url,
                movies.banner_url,
                movies.summary
            FROM movies JOIN movie_genre_relation
            ON movies.id = movie_genre_relation.movie_id
            WHERE movie_genre_relation.genre_id = $1
            ORDER BY 
                CASE WHEN $2 = 'release_date' THEN release_date END DESC,
                CASE WHEN $2 = 'rating' THEN rating END DESC,
            rating DESC,
            release_date DESC
            LIMIT $3
        "#,
        genre,
        order_by,
        query.limit
    )
    .fetch_all(pool)
    .await?;

    let movies = records
        .into_iter()
        .map(|r| {
            
            Movie {
                id: r.id,
                title: r.title,
                duration: r.duration,
                release_date: r.release_date,
                directors: r.directors,
                writers: r.writers,
                stars: r.stars,
                rating: r.rating,
                portrait_url: r.portrait_url,
                banner_url: r.banner_url,
                summary: r.summary
            }
        })
        .collect::<Vec<Movie>>();

    Ok(movies)
}

async fn get_genre_id(
    pool: &PgPool,
    genre: &str,
) -> Result<uuid::Uuid, sqlx::Error> {
    
    let row = sqlx::query!(
        r#"
            SELECT id from genres
            WHERE genre = $1
        "#,
        genre
    )
    .fetch_one(pool)
    .await?;

    Ok(row.id)
}
