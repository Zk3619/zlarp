//! The Kerosene GTA VI landmark directory, bundled as trainer data.
use std::sync::OnceLock;

#[derive(Clone, Debug)]
pub(crate) struct Location {
    pub name: String,
    pub region: String,
    pub x: f32,
    pub y: f32,
    pub z: f32,
}

static LOCATIONS: OnceLock<Vec<Location>> = OnceLock::new();

pub(crate) fn all() -> &'static [Location] {
    LOCATIONS.get_or_init(|| parse(include_str!("../data/kerosene-locations.txt")))
}

pub(crate) fn regions() -> &'static [&'static str] {
    static REGIONS: OnceLock<Vec<&'static str>> = OnceLock::new();
    REGIONS.get_or_init(|| {
        let mut regions: Vec<_> = all().iter().map(|p| p.region.as_str()).collect();
        regions.sort_unstable();
        regions.dedup();
        regions
    })
}

pub(crate) fn region_label(region: &str) -> &str {
    if region == "Counties & Wilderness" {
        larp_core::i18n::text("trainer.landmarks.region.wilderness")
    } else {
        region
    }
}

pub(crate) fn parse(text: &str) -> Vec<Location> {
    text.lines()
        .filter_map(|line| {
            if line.trim().is_empty() || line.trim_start().starts_with('#') {
                return None;
            }
            let mut fields = line.split('|');
            let (_id, x, y, z, region) = (
                fields.next()?,
                fields.next()?,
                fields.next()?,
                fields.next()?,
                fields.next()?,
            );
            let (x, y, z) = (
                x.parse::<f32>().ok()?,
                y.parse::<f32>().ok()?,
                z.parse::<f32>().ok()?,
            );
            if !x.is_finite() || !y.is_finite() || !z.is_finite() {
                return None;
            }
            // Name is field 8; surrounding quotes in the source data are CSV-style.
            let name = fields
                .nth(3)?
                .trim()
                .trim_matches('"')
                .trim()
                .replace("\"\"", "\"");
            if name.is_empty() || region.is_empty() {
                return None;
            }
            Some(Location {
                name,
                region: region.to_owned(),
                x,
                y,
                z,
            })
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bundled_directory_has_expected_shape_and_usable_coordinates() {
        let places = all();
        assert_eq!(places.len(), 1414);
        assert!(places.iter().all(|p| !p.name.is_empty()
            && !p.region.is_empty()
            && p.x.is_finite()
            && p.y.is_finite()
            && p.z.is_finite()));
        assert!(
            places
                .iter()
                .any(|p| p.name == "Ambrosia Hill" && p.z == 0.0)
        );
        assert!(regions().len() >= 4);
    }

    #[test]
    fn malformed_and_non_finite_rows_are_skipped() {
        let rows = parse(
            "# comment\nA|1|2|0|Region|district|category||\"Named Place\"|area\nB|NaN|2|0|Region|d|c||bad|a\nC|1|2|3|Region|d|c||\"\"|a",
        );
        assert_eq!(rows.len(), 1);
        assert_eq!(rows[0].name, "Named Place");
        assert_eq!((rows[0].x, rows[0].y, rows[0].z), (1.0, 2.0, 0.0));
    }
}
