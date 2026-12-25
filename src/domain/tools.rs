use serde::{Serialize, Serializer};

/// A rating with two decimals, the nearest ones: 3.6 as an `f32` is a bit less than 3.6.
pub fn rating_serializer<S: Serializer>(v: &Option<f32>, serializer: S) -> Result<S::Ok, S::Error> {
    let v = v
        .as_ref()
        .map(|v| (*v as f64 * 100.0).round() / 100.0);
    Option::<f64>::serialize(&v, serializer)
}

#[cfg(test)]
mod tests {
    use crate::domain::movie::Movie;

    #[test]
    fn a_rating_stays_the_same_when_written_and_read_again() {
        for rating in 0..=1000 {
            let text = format!("{}", f64::from(rating) / 100.0);
            let mut movie = Movie {
                imdb_rating: Some(text.parse().unwrap()),
                ..Default::default()
            };
            for _ in 0..3 {
                let json = serde_json::to_value(&movie).unwrap();
                assert_eq!(json["imdbRating"].as_f64(), text.parse().ok());
                movie = serde_json::from_value(json).unwrap();
            }
        }
        let json = serde_json::to_value(Movie::default()).unwrap();
        assert!(json["imdbRating"].is_null());
    }
}
