use laravel::db;
use laravel::model::model;

#[model]
pub struct Track {
    pub id: i64,
    pub file: String,
    pub name: String,
    pub artist: String,
    pub remix: Option<String>,
    pub year: Option<i64>,
    pub genre: Option<String>,
    pub is_current: i64,
    pub is_name_found: i64,
    pub is_artist_found: i64,
    pub is_remix_found: i64,
    pub scoring_factor: f64,
}

impl Track {
    pub async fn current() -> laravel::Result<Option<Self>> {
        Self::query().filter(Self::is_current.eq(1)).first().await
    }

    pub async fn next(filters: &[&str]) -> laravel::Result<Option<i64>> {
        let mut query = Self::query();
        for filter in filters {
            let condition = if filter.len() == 4 && filter.bytes().all(|byte| byte.is_ascii_digit())
            {
                let decade = filter.parse::<i64>().expect("four digits") / 10 * 10;
                Self::year.between(decade, decade + 9)
            } else {
                Self::genre.contains(filter)
            };
            query = query.filter(condition);
        }
        let mut track = query.order_by(db::random()).first().await?;
        if track.is_none() && !filters.is_empty() {
            track = Self::query().order_by(db::random()).first().await?;
        }
        let Some(track) = track else { return Ok(None) };
        let id = track.id;
        db::query!(
            "UPDATE tracks SET is_current = 0, is_name_found = 0, is_artist_found = 0,
            is_remix_found = 0, scoring_factor = 1 WHERE is_current = 1"
        )
        .update()
        .await?;
        db::query!("UPDATE tracks SET is_current = 1 WHERE id = {id}")
            .update()
            .await?;
        Ok(Some(id))
    }

    pub async fn popular_genres() -> laravel::Result<Vec<String>> {
        let rows = db::query!("SELECT genre FROM tracks WHERE genre IS NOT NULL")
            .select_as::<String>()
            .await?;
        let mut counts = std::collections::BTreeMap::new();
        for genre in rows {
            for word in genre.split(['/', ' ', '-']).filter(|word| !word.is_empty()) {
                *counts.entry(word.to_lowercase()).or_insert(0_u64) += 1;
            }
        }
        let mut counts: Vec<_> = counts.into_iter().collect();
        counts.sort_by_key(|&(_, count)| std::cmp::Reverse(count));
        Ok(counts.into_iter().take(15).map(|(name, _)| name).collect())
    }
}
