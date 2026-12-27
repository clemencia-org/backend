use crate::{entities, error};
use sea_orm::{ActiveModelTrait, ColumnTrait, EntityTrait, QueryFilter};
use tracing::debug;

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
    debug!("Attempting to find courses for user {user_id}");

    let courses = entities::enrollment::Entity::find()
        .filter(entities::enrollment::Column::UserId.eq(user_id))
        .all(db)
        .await
        .inspect_err(|e| tracing::error!("Finding user's enrolled courses failed: {e}"))?;

    let (_, courses) = unzip(into_enrollments(courses));

    debug!("Found courses: {:?}", courses);

    Ok(courses)
}

pub async fn enroll(
    db: &sea_orm::DatabaseConnection,
    user_id: i64,
    course_id: i64,
) -> Result<(), error::Code> {
    let courses = courses(db, user_id).await?;
    if courses.contains(&course_id) {
        return Err(error::Code::UserAlreadyEnrolledInCourse);
    }

    let active = entities::enrollment::ActiveModel {
        user_id: sea_orm::Set(user_id),
        course_id: sea_orm::Set(course_id),
    };

    active
        .insert(db)
        .await
        .inspect_err(|e| debug!("Inserting user-course enrollment failed: {e}"))?;

    Ok(())
}
