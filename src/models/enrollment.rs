use sea_orm::{ColumnTrait, EntityTrait, QueryFilter};

use crate::{entities, error};

impl From<entities::enrollment::Model> for (i64, i64) {
    fn from(value: entities::enrollment::Model) -> Self {
        (value.user_id, value.course_id)
    }
}

fn into_enrollments(value: Vec<entities::enrollment::Model>) -> Vec<(i64, i64)> {
    let pairs: Vec<(i64, i64)> = value.into_iter().map(Into::into).collect();
    pairs
}

fn unzip(pairs: Vec<(i64, i64)>) -> (Vec<i64>, Vec<i64>) {
    let mut users = Vec::with_capacity(pairs.len());
    let mut courses = Vec::with_capacity(pairs.len());

    for (user, course) in pairs {
        users.push(user);
        courses.push(course);
    }

    (users, courses)
}

pub async fn courses(
    db: &sea_orm::DatabaseConnection,
    user_id: i64,
) -> Result<Vec<i64>, error::Code> {
    let courses = entities::enrollment::Entity::find()
        .filter(entities::enrollment::Column::UserId.eq(user_id))
        .all(db)
        .await?;

    let (_, courses) = unzip(into_enrollments(courses));

    Ok(courses)
}
