//! The settings file: an ini of `key = value` lines under `[section]`
//! headers, with `;` or `#` comments. Kept as its lines, so that a value
//! changed from the menu replaces its one line and every comment stays.

use larp_game::settings::{Page, SETTINGS, Setting, When};

#[derive(Clone)]
pub(super) struct File {
    lines: Vec<String>,
}

/// One `key = value` line: its number (from 1), the key and the value,
/// trimmed, without an inline comment.
pub(super) struct Entry<'a> {
    pub(super) line: usize,
    pub(super) key: &'a str,
    pub(super) value: &'a str,
}

/// A line's key and value, if it is a `key = value` line.
fn entry(line: &str) -> Option<(&str, &str)> {
    let t = line.trim();
    if t.is_empty() || t.starts_with([';', '#', '[']) {
        return None;
    }
    let (key, value) = t.split_once('=')?;
    let value = value.split([';', '#']).next().unwrap_or("");
    Some((key.trim(), value.trim()))
}

/// A `key = value` line's inline comment, from its `;` or `#` on (what
/// [`entry`] leaves out of the value), trailing spaces left out.
fn inline_comment(line: &str) -> Option<&str> {
    let (_, value) = line.split_once('=')?;
    let at = value.find([';', '#'])?;
    Some(value[at..].trim_end())
}

/// The section a page's options are in.
pub(super) fn section(page: Page) -> &'static str {
    match page {
        Page::Picture => "picture",
        Page::Subtitle => "subtitle",
        Page::Performance => "performance",
        Page::Untested => "untested",
    }
}

impl File {
    pub(super) fn parse(text: &str) -> File {
        // A byte order mark (an editor's "UTF-8 with BOM") would otherwise
        // stay on the first line and hide its key, as `controls.ini` skips it.
        File {
            lines: text
                .trim_start_matches('\u{FEFF}')
                .lines()
                .map(|l| {
                    match entry(l)
                        .and_then(|(k, _)| larp_game::settings::renamed_key(k).map(|new| (k, new)))
                    {
                        // An option's old key is read, and saved again, as its current one.
                        Some((old, new)) => l.replacen(old, new, 1),
                        None => l.to_owned(),
                    }
                })
                .collect(),
        }
    }

    /// Lines that are not entries, comments, blank or a section header.
    pub(super) fn strays(&self) -> impl Iterator<Item = usize> + '_ {
        self.lines.iter().enumerate().filter_map(|(i, l)| {
            let t = l.trim();
            let plain = t.is_empty()
                || t.starts_with([';', '#'])
                || (t.starts_with('[') && t.ends_with(']'));
            (!plain && entry(l).is_none()).then_some(i + 1)
        })
    }

    pub(super) fn entries(&self) -> impl Iterator<Item = Entry<'_>> {
        self.lines.iter().enumerate().filter_map(|(i, l)| {
            entry(l).map(|(key, value)| Entry {
                line: i + 1,
                key,
                value,
            })
        })
    }

    /// `key = value` in place of the key's last line; a key the file does
    /// not have goes at the end of its section, a section it does not have
    /// at the end of the file. The replaced line's inline comment stays
    /// after the new value.
    pub(super) fn set(&mut self, key: &str, value: &str, page: Page) {
        self.set_with_comments(key, value, page, &[]);
    }

    /// Set a key, and for a newly added key write the same `; label. about`
    /// and `; Values: ...` comments a fresh `default_text()` would. Tools
    /// that read the file (the F10 menu and the SixM launcher) need those
    /// lines to offer a switch, a choice list or a number box instead of a
    /// bare text box. An existing key keeps its own comments untouched.
    pub(super) fn set_with_comments(
        &mut self,
        key: &str,
        value: &str,
        page: Page,
        comments: &[String],
    ) {
        let line = format!("{key} = {value}");
        if let Some(i) = self
            .lines
            .iter()
            .rposition(|l| entry(l).is_some_and(|(k, _)| k == key))
        {
            self.lines[i] = match inline_comment(&self.lines[i]) {
                Some(comment) => format!("{line} {comment}"),
                None => line,
            };
            return;
        }
        let header = format!("[{}]", section(page));
        match self.lines.iter().position(|l| l.trim() == header) {
            Some(start) => {
                // After the section's last entry, or its header.
                let end = self.lines[start + 1..]
                    .iter()
                    .position(|l| l.trim().starts_with('['))
                    .map_or(self.lines.len(), |n| start + 1 + n);
                let after = (start + 1..end)
                    .rev()
                    .find(|&i| entry(&self.lines[i]).is_some())
                    .unwrap_or(start);
                let at = after + 1;
                self.lines.splice(
                    at..at,
                    comments.iter().map(|c| format!("; {c}")).chain(std::iter::once(line)),
                );
            }
            None => {
                self.lines.push(String::new());
                self.lines.push(header);
                for comment in comments {
                    self.lines.push(format!("; {comment}"));
                }
                self.lines.push(line);
            }
        }
    }

    pub(super) fn get(&self, key: &str) -> Option<&str> {
        self.entries()
            .filter(|e| e.key == key)
            .last()
            .map(|e| e.value)
    }

    pub(super) fn remove(&mut self, key: &str) {
        self.lines
            .retain(|line| !entry(line).is_some_and(|(k, _)| k == key));
    }

    pub(super) fn text(&self) -> String {
        let mut text = self.lines.join("\n");
        text.push('\n');
        text
    }
}

/// The values an option takes, for its comment and for a warning.
pub(super) fn values(setting: &Setting) -> String {
    let numbers: Vec<Option<i64>> = setting
        .choices
        .iter()
        .map(|c| c.text.parse::<i64>().ok().filter(|&n| n as f64 == c.value))
        .collect();
    let consecutive = numbers.len() > 4
        && numbers.iter().all(Option::is_some)
        && numbers
            .windows(2)
            .all(|w| w[1].unwrap() == w[0].unwrap() + 1);
    if consecutive {
        return format!(
            "default, {} to {}",
            setting.choices[0].text,
            setting.choices[setting.choices.len() - 1].text
        );
    }
    let mut out = String::from("default");
    for c in setting.choices {
        out.push_str(", ");
        out.push_str(c.text);
    }
    out
}

/// When a change takes effect, as the file's comments say it (always English).
pub(super) fn when(when: When) -> String {
    match when {
        When::Now => "Takes effect at once.".into(),
        When::Reset => {
            "Takes effect at once: the title makes its renderer's resources again.".into()
        }
        When::Start(why) => format!("Takes effect at the next start ({why})."),
    }
}

/// Localised version of [`when`] for the F10 overlay menu.
pub(super) fn when_localized(when: When) -> String {
    match when {
        When::Now => larp_core::i18n::text("menu.effect.now").to_owned(),
        When::Reset => larp_core::i18n::text("menu.effect.reset").to_owned(),
        When::Start(why) => {
            larp_core::i18n::format("menu.effect.start", &[&localize_start_reason(why)])
        }
    }
}

fn localize_start_reason(why: &str) -> &str {
    let key = match why {
        "the live resolution hooks or requested dimensions are unavailable" => {
            "setting.start_reason.resolution"
        }
        "no hook of the condition of the settings manager's update" => {
            "setting.start_reason.no_update_hook"
        }
        "neither DLSS nor FSR is there, or no hook of the title's frame reset" => {
            "setting.start_reason.no_upscaler_or_reset"
        }
        "host GPU upload buffers are chosen once at device startup" => {
            "setting.start_reason.gpu_upload"
        }
        "intro movies are selected before the title starts" => "setting.start_reason.intro",
        "the display is told to the title, and the swap chain's colour space chosen, once at start" => {
            "setting.start_reason.hdr_output"
        }
        "the display is told to the title once, at start" => "setting.start_reason.hdr_peak",
        "the experimental HUD frame reset is unavailable" => "setting.start_reason.hud_reset",
        "switching to or from XeFG changes the swap chain" => "setting.start_reason.xefg",
        _ => return why,
    };
    larp_core::i18n::text(key)
}

/// The two comment lines that describe an option in the file, without the
/// leading `; `. Shared by a fresh file and by `fill_added_defaults` so a key
/// added to an older install is just as readable to the F10 menu and to the
/// launcher as one written on the first start.
pub(super) fn setting_comments(setting: &Setting) -> Vec<String> {
    let mut tail = format!("Values: {}. {}", values(setting), when(setting.when));
    if let Some(var) = setting.env {
        tail.push_str(&format!(" {var} wins over it."));
    }
    vec![format!("{}. {}", setting.label, setting.about), tail]
}

/// The file as it is written when there is none: every option at its
/// default, including the layer's uncapped display timing.
pub(super) fn default_text() -> String {
    let mut out = String::from(
        "; The compatibility layer's settings for this title: the title's graphics settings, which the
; console build has no menu for, and the layer's own options.
;
; `default` uses the title's own value, except for the layer's options and display timing:
; frame_rate defaults to unlimited and sync_interval to off. The F10 menu shows the same options and writes
; each change here at once, keeping these comments. An environment variable that sets the same thing
; (each option's comment names it) wins over this file. Unknown keys and values not listed are
; reported in the log and ignored.
",
    );
    for page in [
        Page::Picture,
        Page::Subtitle,
        Page::Performance,
        Page::Untested,
    ] {
        out.push('\n');
        match page {
            Page::Picture => out.push_str("; Settings whose effect was read in the title's code.\n"),
            Page::Subtitle => out.push_str(
                "; Subtitles: language, speakers, the two bands and the lyric list.\n",
            ),
            Page::Performance => out.push_str(
                "; CPU and scheduling performance options; a restart is often required.\n",
            ),
            Page::Untested => out.push_str(
                "; Untested: settings the title reads whose effect on this host is not known. Quality levels:\n\
                 ; low, medium, high, ultra.\n",
            ),
        }
        out.push_str(&format!("[{}]\n", section(page)));
        for s in SETTINGS.iter().filter(|s| s.page == page) {
            out.push('\n');
            for comment in setting_comments(s) {
                out.push_str(&format!("; {comment}\n"));
            }
            out.push_str(&format!("{} = default\n", s.key));
        }
    }
    // The layer's own keys (`super::LAYER_KEYS`), not in the menu.
    out.push_str("\n; ");
    out.push_str(larp_core::i18n::text("settings.layer.folders"));
    out.push_str("\n[layer]\n\n; ");
    out.push_str(larp_core::i18n::text("settings.layer.pipeline_cache.about"));
    out.push_str("\npipeline_cache_dir = default\n");
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_byte_order_mark_does_not_hide_the_first_line() {
        // Notepad's "UTF-8 with BOM" and PowerShell 5's `-Encoding UTF8`
        // start the file with U+FEFF.
        let file = File::parse("\u{FEFF}upscaler = fsr ; comment\n[picture]\nreflex = on\n");
        let entries: Vec<(&str, &str)> = file.entries().map(|e| (e.key, e.value)).collect();
        assert_eq!(entries, [("upscaler", "fsr"), ("reflex", "on")]);
        assert_eq!(file.strays().count(), 0);

        let commented = File::parse("\u{FEFF}; The settings\n[picture]\n");
        assert_eq!(commented.strays().count(), 0);
    }

    #[test]
    fn mixed_aliases_keep_last_value_comments_and_preset_backup() {
        let mut file = File::parse(
            "[untested]\ntex_lod_scale_hd = 0.5 ; earlier\ntexture_distance_hd_models = 2 # newest\nperformance_backup_texture_detail = full\n",
        );
        assert_eq!(file.get("texture_distance_hd_models"), Some("2"));
        file.set("texture_distance_hd_models", "1", Page::Untested);
        assert!(
            file.text()
                .contains("texture_distance_hd_models = 1 # newest")
        );
        assert_eq!(file.get("performance_backup_texture_detail"), Some("full"));
        assert_eq!(
            File::parse(&file.text()).get("texture_distance_hd_models"),
            Some("1")
        );
    }

    #[test]
    fn an_old_key_is_read_and_saved_as_the_current_one() {
        let mut file =
            File::parse("[untested]\ntex_lod_scale_buildings = 0.75 ; mine\nlod_scale = 2\n");
        let keys: Vec<(String, String)> = file
            .entries()
            .map(|e| (e.key.to_owned(), e.value.to_owned()))
            .collect();
        assert_eq!(
            keys[0],
            ("texture_distance_buildings".to_owned(), "0.75".to_owned())
        );
        assert_eq!(
            keys[1],
            ("object_detail_distance".to_owned(), "2".to_owned())
        );
        file.set("texture_distance_buildings", "1", Page::Untested);
        assert_eq!(
            file.text(),
            "[untested]\ntexture_distance_buildings = 1 ; mine\nobject_detail_distance = 2\n"
        );
    }

    #[test]
    fn a_value_changed_from_the_menu_keeps_its_lines_comment() {
        let mut file = File::parse(
            "[picture]\nupscaler = fsr ; best on my card\nreflex = on # boost stutters\nsharpening = 0.5\n",
        );
        file.set("upscaler", "dlss", Page::Picture);
        file.set("reflex", "off", Page::Picture);
        file.set("sharpening", "0.2", Page::Picture);
        assert_eq!(
            file.text(),
            "[picture]\nupscaler = dlss ; best on my card\nreflex = off # boost stutters\nsharpening = 0.2\n"
        );
        let entries: Vec<(&str, &str)> = file.entries().map(|e| (e.key, e.value)).collect();
        assert_eq!(
            entries,
            [
                ("upscaler", "dlss"),
                ("reflex", "off"),
                ("sharpening", "0.2")
            ]
        );
    }

    #[test]
    fn hdr_restart_reasons_are_localized() {
        assert_eq!(
            localize_start_reason("the display is told to the title once, at start"),
            larp_core::i18n::text("setting.start_reason.hdr_peak")
        );
        assert_eq!(
            localize_start_reason(
                "the display is told to the title, and the swap chain's colour space chosen, once at start"
            ),
            larp_core::i18n::text("setting.start_reason.hdr_output")
        );
    }
}
