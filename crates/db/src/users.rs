use sqlx::{Pool, Postgres, pool, postgres};

pub async fn create_users(
    pool: &Pool<Postgres>,
    email: &str,
    password: &str,
) -> Result<User, sqlx::Error> {
    let user = sqlx::query_as!(
        User,
        r#"
        INSERT INTO users(email, password)
        VALUES($1, $2)
        RETURNING id, email, password
        "#,
        email,
        password
    )
    .fetch_one(pool)
    .await?;

    Ok(user)
}

#[derive(Debug)]
pub struct User{
    pub id  : uuid::Uuid,
    pub email : String,
    pub password : String
}
pub async fn find_users_by_email(pool:&Pool<Postgres>,email : &str) -> Result<Option<User>,sqlx::Error>{
    let user = sqlx::query_as!(
        User,
        r#"
            SELECT id,email,password
            from users 
            WHERE email = $1
        "#,
        email
    )
    .fetch_optional(pool).await?;
    Ok(user)
}