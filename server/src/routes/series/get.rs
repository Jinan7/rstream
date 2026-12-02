use actix_web::{HttpResponse, web};
use chrono::NaiveDate;
use sqlx::PgPool;

use crate::errors::internal_server_error;




#[derive(serde::Serialize, Debug)]
pub struct Series {
    pub id: uuid::Uuid,
    pub title: String,
    #[serde(rename = "releaseDate")]
    pub release_date: NaiveDate,
    pub duration: i32,
    #[serde(rename = "imdbRating")]
    pub imdb_rating: f64,
    pub popularity: i32,
    pub directors: Vec<String>,
    pub writers: Vec<String>,
    pub stars: Vec<String>,
    pub summary: String,
    pub portrait_url: String,
    pub banner_url: String
}

#[derive(serde::Serialize)]
pub struct ResponsePayload {
    series: Vec<Series>
}
    


pub async fn get(
    pool: web::Data<PgPool>
) -> Result<HttpResponse, actix_web::Error> {
    
    let series = select_all_series(&pool)
        .await
        .map_err(internal_server_error)?;

    let response = HttpResponse::Ok()
        .json(ResponsePayload {
            series
        });
    Ok(response)
}


async fn select_all_series(
    pool: &PgPool,
) -> Result<Vec<Series>, sqlx::Error> {

    let records = sqlx::query!(
        r#"
            SELECT 
                series.id,
                title,
                duration,
                release_date,
                directors,
                writers,
                stars,
                imdb_rating,
                popularity,
                portrait_url,
                banner_url,
                summary
             FROM series
        "#
    )
    .fetch_all(pool)
    .await?;
    
    

    let series = records
        .into_iter()
        .map(|r| {
            
            Series {
                id: r.id,
                title: r.title,
                duration: r.duration,
                release_date: r.release_date,
                directors: r.directors,
                writers: r.writers,
                stars: r.stars,
                imdb_rating: r.imdb_rating,
                popularity: r.popularity,
                portrait_url: r.portrait_url,
                banner_url: r.banner_url,
                summary: r.summary
            }
        })
        .collect::<Vec<Series>>();

    Ok(series)
}