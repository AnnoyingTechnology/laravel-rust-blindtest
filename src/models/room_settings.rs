use laravel::db::Json;
use laravel::model::{model, update};
use laravel::str::Str;
use serde_json::{Value, json};

/// The settings every player in the room shares, which choose the tracks a plain `/next` draws.
/// The table holds one row, which its migration creates.
#[model(table = "room_settings")]
pub struct RoomSettings {
    pub id: i64,
    /// Words from the library's popular genres. With none selected, `/next` draws every genre.
    pub genres: Json<Vec<String>>,
    /// The first and last years `/next` draws from. `None` stands for the library's earliest or
    /// latest year, as before anyone chooses a period.
    pub from_year: Option<i64>,
    pub to_year: Option<i64>,
}

impl RoomSettings {
    /// The room's settings, from the row the migration created.
    pub async fn current() -> laravel::Result<Self> {
        Self::find_or_fail(1).await
    }

    /// Selects every genre and the library's full period.
    pub async fn reset() -> laravel::Result<()> {
        update!(Self::query() {
            genres: Vec::<String>::new(),
            from_year: None::<i64>,
            to_year: None::<i64>,
        })
        .await?;
        Ok(())
    }

    /// The chosen first and last years, given the library's earliest and latest, `years`. `None`
    /// when no track has a year.
    pub fn period(&self, years: Option<(i64, i64)>) -> Option<(i64, i64)> {
        let (earliest, latest) = years?;
        Some((
            self.from_year.unwrap_or(earliest),
            self.to_year.unwrap_or(latest),
        ))
    }

    /// The chosen period, when it is narrower than the library's `years`. `/next` then draws only
    /// tracks from those years, so it leaves out tracks without a year.
    pub fn narrowed_period(&self, years: Option<(i64, i64)>) -> Option<(i64, i64)> {
        self.period(years).filter(|&period| Some(period) != years)
    }

    /// What a plain `/next` draws from, such as "House, Techno · 1995–2005", or `None` for every
    /// track of the library, whose earliest and latest years are `years`.
    pub fn summary(&self, years: Option<(i64, i64)>) -> Option<String> {
        let mut parts = Vec::new();
        if !self.genres.is_empty() {
            let genres: Vec<String> = self
                .genres
                .iter()
                .map(|genre| genre.upper_first())
                .collect();
            parts.push(genres.join(", "));
        }
        match self.narrowed_period(years) {
            Some((from, to)) if from == to => parts.push(from.to_string()),
            Some((from, to)) => parts.push(format!("{from}–{to}")),
            None => {}
        }
        (!parts.is_empty()).then(|| parts.join(" · "))
    }

    /// The settings as every browser shows them, in the room page and the `room.settings` event.
    pub fn shown(&self, years: Option<(i64, i64)>) -> Value {
        let (from_year, to_year) = self.period(years).unzip();
        json!({
            "genres": self.genres,
            "from_year": from_year,
            "to_year": to_year,
            "summary": self.summary(years),
        })
    }
}
