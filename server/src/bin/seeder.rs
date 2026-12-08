use std::io::Read;
use actix_web_server::{configuration::get_configuration, s3::put::put_presigned, };
use reqwest::Body;
use serde::Deserialize;
use serde_json;
use chrono::NaiveDate;
use sqlx::{Executor, PgPool, Postgres, Row, Transaction};
use tracing_subscriber::fmt::format;

const FIVE_GB: u64 = 5 * 1024 * 1024;
#[derive(Debug, Deserialize)]
struct Movie {
    pub id: Option<uuid::Uuid>,
    pub title: String,
    pub release_date: NaiveDate,
    pub rating: f64,
    pub duration: i32,
    pub genres: Vec<String>,
    pub stars: Vec<String>,
    pub directors: Vec<String>,
    pub writers: Vec<String>,
    pub summary: String,
}
#[tokio::main]
async fn main() {
    let mut contents = String::new();
    let mut file = std::fs::File::open("/home/jinan/Desktop/rstream/crawler/movies.json").expect("failed to open file");

    file.read_to_string(&mut contents).expect("failed to read file contents");

    let mut movies: Vec<Movie> = serde_json::from_str(&contents).expect("failed to parse contents");

    let config = get_configuration().expect("failed to get configuration");

    let pool = PgPool::connect_with(config.database.with_db()).await.expect("failed to connect to database");
    let s3_client = config.get_s3_client().await;
    let bucket = config.s3.bucket;
    let expires_in = config.s3.presigned_expires_in;
    let cloudfront_domain = config.cloudfront.domain;
    insert_movies(&pool, &mut movies).await;

    for movie in movies {

        if let Some(movie_id) = movie.id {
            match std::fs::File::open(format!("/home/jinan/Desktop/rstream/crawler/images/{}/portrait.jpg", movie.title)) {
                Ok(file) => {
                    insert_portrait(&pool,"movies", movie_id, file, &s3_client, &bucket, expires_in, &cloudfront_domain).await;
                }

                Err(e) => {
                    println!("{:?}", e);
                }
            }

            match std::fs::File::open(format!("/home/jinan/Desktop/rstream/crawler/images/{}/banner.jpg", movie.title)) {
                Ok(file) => {
                    insert_banner(&pool,"movies", movie_id, file, &s3_client, &bucket, expires_in, &cloudfront_domain).await;
                }

                Err(e) => {
                    println!("{:?}", e);
                }
            }
            
        }
        
    }

}

async fn update_movie_portrait(
    pool: &PgPool,
    id: uuid::Uuid,
    url: &str,
) {

    sqlx::query!(
                r#"
                    UPDATE movies
                    SET portrait_url = $2
                    WHERE id = $1
                "#,
                id,
                url

    )
    .execute(pool)
    .await
    .expect("failed to update movie portrait");
}

async fn update_movie_banner(
    pool: &PgPool,
    id: uuid::Uuid,
    url: &str,
) {

    sqlx::query!(
                r#"
                    UPDATE movies
                    SET banner_url = $2
                    WHERE id = $1
                "#,
                id,
                url

    )
    .execute(pool)
    .await
    .expect("failed to update movie banner");
}

async fn insert_portrait(
    pool: &PgPool,
    tv: &str,
    id: uuid::Uuid,
    mut file: std::fs::File,
    client: &aws_sdk_s3::Client,
    bucket: &str,
    expires_in: u64,
    cloudfront_domain: &str,
) {

    let file_size = file.metadata().expect("failed to read file metadata").len();

    if file_size < FIVE_GB {
        let key = format!("{}/{}/portrait/portrait.jpg",tv,id);
        let presigned_url = put_presigned(client, bucket, &key, expires_in).await.expect("failed to get presigned url");

        let mut buffer = vec![0;file_size as usize];
        file.read(&mut buffer).expect("failed to read file");
        if let Ok(_) = reqwest::Client::new()
            .put(presigned_url)
            .body(Body::from(buffer))
            .send()
            .await {
                    println!("Successfully uploaded {}", key);
                    let url = format!("https://{}/{}", cloudfront_domain, key);
                    update_movie_portrait(pool, id, &url).await;
               
            }

        

    }
    
}

async fn insert_banner(
    pool: &PgPool,
    tv: &str,
    id: uuid::Uuid,
    mut file: std::fs::File,
    client: &aws_sdk_s3::Client,
    bucket: &str,
    expires_in: u64,
    cloudfront_domain: &str
) {
    let file_size = file.metadata().expect("failed to read file metadata").len();
    if file_size < FIVE_GB {
        let key = format!("{}/{}/banner/banner.jpg",tv,id,);
        let presigned_url = put_presigned(client, bucket, &key, expires_in).await.expect("failed to get presigned url");

        let mut buffer = vec![0;file_size as usize];
        file.read(&mut buffer).expect("failed to read file");
        if let Ok(_) = reqwest::Client::new()
            .put(presigned_url)
            .body(Body::from(buffer))
            .send()
            .await {
                println!("Successfully uploaded {}", key);
                let url = format!("https://{}/{}", cloudfront_domain, key);
                update_movie_banner(pool, id, &url).await;
            }

        
    }
    
}


async fn insert_movies(
    pool: &PgPool,
    movies: &mut Vec<Movie>
) {
    
    let mut movie_ids: Vec<uuid::Uuid> = Vec::new();

    for movie in movies {
        let mut transaction = pool.begin().await.expect("failed to start transaction");

        let res: Result<uuid::Uuid, sqlx::Error> = match insert_movie(&mut transaction, movie).await {
            Ok(id) => {
                insert_genres(
                    &mut transaction, 
                    id, 
                    &movie.genres,
                ).await.expect("failed to insert genre");
                transaction.commit().await.expect("failed to commit transaction");

                Ok(id)
            }
            Err(e) => {
                
                Err(e)
            }
        };
        
        match res {
            Ok(id) => {
                movie.id = Some(id);
            }
            Err(_) => {

            }
        }
        
    }

}

async fn insert_movie(
    transaction: &mut Transaction<'_, Postgres>,
    movie: &Movie,
) -> Result<uuid::Uuid, sqlx::Error> {

    let id = uuid::Uuid::now_v7();
    let query = sqlx::query!(
        r#"INSERT INTO movies (
            id,
            title,
            release_date,
            duration,
            rating,
            directors,
            writers,
            stars,
            summary,
            portrait_url,
            banner_url,
            video_url,
            hls_url
        )
        VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, '', '', '', '')"#,
        id,
        movie.title,
        movie.release_date,
        movie.duration,
        movie.rating,
        &movie.directors,
        &movie.writers,
        &movie.stars,
        movie.summary,
    );

    transaction.execute(query)
    .await
    .expect("failed to execute query");

    Ok(id)
}

async fn insert_genres(
    transaction: &mut Transaction<'_, Postgres>,
    movie_id: uuid::Uuid,
    genres: &Vec<String>
) -> Result<(), sqlx::Error> {

    
    for genre in genres {
        let id = uuid::Uuid::now_v7();
        match get_genre_id(transaction, &genre).await {

            Ok(genre_id) => {
                let query = sqlx::query!(
                    r#"
                        INSERT INTO movie_genre_relation(
                            id,
                            movie_id,
                            genre_id
                        )
                        VALUES ($1, $2, $3)
                    "#,

                    id,
                    movie_id,
                    genre_id,
                );

                transaction
                    .execute(query)
                    .await?;
            }
            Err(e) => {
                
            }
        }            
    }

    Ok(())
}

async fn get_genre_id(
    transaction: &mut Transaction<'_, Postgres>,
    genre: &str,
) -> Result<uuid::Uuid, sqlx::Error> {

    let query = sqlx::query!(
        r#"
            SELECT id from genres
            WHERE genre = $1
        "#,
        genre
    );

    let record = transaction
        .fetch_one(query)
        .await?;

    let id: uuid::Uuid = record.try_get("id")?;
    Ok(id)
}