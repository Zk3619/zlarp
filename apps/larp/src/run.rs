use std::path::Path;

use anyhow::{Context, Result};

use crate::{Console, Unimplemented};

pub fn run(
    exe: &Path,
    unimplemented: Unimplemented,
    strict: bool,
    execute: bool,
    console: Option<Console>,
    stream_budget: Option<u64>,
    card_budget: Option<u64>,
    title_args: &[String],
) -> Result<()> {
    use larp_hle::{HleResolver, HostPolicy};
    use larp_loader::{BindReport, UnimplementedPolicy, WithTitleDlls};
    use std::sync::Arc;

    // A title that relaunched itself: the old process must be gone first.
    larp_hle::modules::lifecycle::wait_for_previous();
    let cfg = larp_core::Config::load()?;
    let original = std::fs::read(exe).with_context(|| format!("reading {}", exe.display()))?;
    let prepared = larp_loader::prepare(&original)?;
    let original_hash = prepared.original_hash.clone();
    let hash = prepared.original_hash.to_hex();
    let build = larp_game::identify(&hash);
    match build {
        Some(build) => println!("build          {} ({hash})", build.label),
        None => println!("build          unknown ({hash})"),
    }

    let title_dir = exe.parent().unwrap_or(Path::new("."));
    // A missing manifest leaves id 0 and no storage quota.
    let manifest =
        std::fs::read_to_string(title_dir.join("MicrosoftGame.config")).unwrap_or_default();
    let title = larp_hle::runtime::Title::from_manifest(&manifest);
    let settings = cfg
        .data_dir
        .join(format!("{:08X}", title.id))
        .join("settings.ini");
    // Older installs have no lines for F10 keys added by this build. Write
    // their defaults before the startup readers look at the file, so both
    // the first run and later F10 edits see the same saved keys.
    larp_hle::settings::ensure_startup_defaults(&settings);
    larp_hle::settings::apply_startup_env(&settings);
    larp_hle::modules::bink::configure_intro(larp_hle::settings::skip_intro_at_start(&settings));
    let keep = larp_hle::settings::layer_value(&settings, "keep_graphics_pipelines");
    let keep_env = std::env::var_os("LARP_KEEP_GRAPHICS_PIPELINES");
    larp_hle::modules::d3d12x::configure_graphics_pipeline_residency(keep_graphics_pipelines(
        keep_env.as_deref(),
        keep.as_deref(),
    ));
    let images = cfg.cache_subdir("images")?;
    larp_hle::modules::d3d12x::use_shader_cache(
        cfg.cache_subdir("shaders")?,
        pipelines_dir(&cfg, &settings)?,
    );
    // Our replacement shaders, before the title starts.
    larp_hle::modules::d3d12x::shader_replace::open().map_err(anyhow::Error::msg)?;
    // DirectStorage's decoded results, beside the translations.
    larp_hle::modules::dstorage::use_cache(cfg.cache_subdir("dstorage")?);
    // Retain the mapped image until the watchdog guard has joined its worker.
    let image = Arc::new(larp_loader::load(&prepared, &images)?);
    // The title's watchdog is fed while a draw or dispatch waits for its
    // pipeline (`larp_gpu::pipeline`, "wait for every pipeline").
    if let Some(heartbeat) = larp_loader::watchdog_heartbeat(image.base(), &original_hash) {
        larp_hle::modules::d3d12x::feed_watchdog_at(heartbeat);
    }
    // The program is mapped from the copy `load` wrote: the file's bytes
    // and their patched copy are not read again, and were held for the
    // whole run (two blocks of 114.7 MB each for the title, in
    // physical memory: one run's memory map).
    drop(prepared);
    larp_hle::runtime::set_main_image(image.base());
    larp_hle::runtime::set_image_path(image.base(), exe);
    larp_hle::modules::kernel::set_title_args(exe, title_args);
    println!(
        "mapped at      {:#x} (preferred {:#x})",
        image.base(),
        image.info().image_base
    );
    let resolver = HleResolver::new(if strict {
        HostPolicy::none()
    } else {
        HostPolicy::default()
    });
    let wanted = |dll: &str| title_dll(&resolver.host, dll);
    let storage = cfg.data_subdir(&format!("{:08X}/storage", title.id))?;
    println!(
        "title          {:08X}, storage {} ({} MB)",
        title.id,
        storage.display(),
        title.storage_bytes >> 20
    );
    // The console's fixed drives: the package as `G:`, temporary files `T:`.
    larp_hle::modules::files::mount_at('G', title_dir);
    let temp = cfg.data_subdir(&format!("{:08X}/temp", title.id))?;
    larp_hle::modules::files::mount_at('T', &temp);
    larp_hle::runtime::set_title(larp_hle::runtime::Title { storage, ..title });
    // The command line's console, else the one chosen in the settings menu
    // (kept beside the settings file), else Series X.
    let chosen = larp_hle::settings::chosen_console(&larp_hle::runtime::title().settings_file());
    larp_hle::settings::console_from_command_line(console.is_some());
    let console = console.unwrap_or(if chosen == Some(true) {
        Console::SeriesS
    } else {
        Console::SeriesX
    });
    larp_hle::console::set(match console {
        Console::SeriesX => larp_hle::console::Console::SeriesX,
        Console::SeriesS => larp_hle::console::Console::SeriesS,
    });
    println!("console        {}", larp_hle::console::current().name());
    larp_hle::cardmem::ask(card_budget.map(|mb| mb << 20));
    let dlls = larp_loader::load_title_dlls(image.info(), title_dir, &images, &wanted)?;
    for (name, dll) in &dlls {
        println!("title dll      {name} at {:#x}", dll.base());
        larp_hle::runtime::set_image_path(dll.base(), &title_dir.join(name));
    }

    let policy = match unimplemented {
        Unimplemented::Trap => UnimplementedPolicy::Trap,
        Unimplemented::Zero => UnimplementedPolicy::ReturnZero,
    };
    let with_dlls = WithTitleDlls {
        inner: &resolver,
        dlls: &dlls,
    };
    // The title's Bink exports go through the movie skipper when
    // the saved intro choice or LARP_SKIP_BINK / LARP_SKIP_INTRO ask for it.
    let with_dlls = larp_hle::modules::bink::SkipMovies { inner: &with_dlls };
    let show = |name: &str, report: BindReport| {
        println!(
            "bound          {name}: {} hle, {} host, {} title, {} missing",
            report.hle,
            report.host,
            report.title,
            report.missing.len()
        );
        for m in &report.missing {
            println!("  missing      {}!{}", m.dll, m.symbol);
        }
    };
    for (name, dll) in &dlls {
        show(name, dll.bind_imports(&with_dlls, policy)?);
    }
    let exe_name = exe.file_name().unwrap_or_default().to_string_lossy();
    show(&exe_name, image.bind_imports(&with_dlls, policy)?);
    if !execute {
        println!("not executing (pass --execute to start the title)");
        return Ok(());
    }
    // Native PlayStation button prompts (Cross / Circle / Square / Triangle / L1-R2 / Touchpad)
    // and PC Keyboard key-cap prompts:
    //   LARP_PROMPTS=auto (default):
    //     auto/mnk -> live keyboard palette retaining native controller icons
    //     connected DualSense/DS4 at startup -> native PlayStation icons
    //     pad -> native controller icons only
    //   LARP_PROMPTS=playstation|ps|dualsense: force PlayStation prompts
    //   LARP_PROMPTS=keys|keycaps|keyboard|kb: force PC keyboard key-cap prompts
    //   LARP_PROMPTS=xbox: keep stock Xbox prompts
    {
        let style = match prompts_asked(std::env::var_os("LARP_PROMPTS").as_deref()) {
            PromptsAsked::Auto => auto_prompt_style(),
            PromptsAsked::Xbox => None,
            PromptsAsked::Forced(style) => Some(style),
        };
        if let Some(style) = style {
            let label = match style {
                larp_game::prompts::Style::PlayStation => "PlayStation symbols",
                larp_game::prompts::Style::Nintendo => "Nintendo labels",
                larp_game::prompts::Style::KeyCaps => "Keyboard key caps",
                larp_game::prompts::Style::KeyCapsPlayStation => {
                    "Live keyboard / PlayStation symbols"
                }
            };

            if matches!(
                style,
                larp_game::prompts::Style::KeyCaps | larp_game::prompts::Style::KeyCapsPlayStation
            ) {
                larp_game::prompts::hook::set_live_icon_resolver(
                    larp_hle::modules::gameinput::mouse::live_icon_for,
                );
            }

            if let Some(b) = build {
                match unsafe { larp_game::prompts::hook::install(&image, b.key_prompts, style) } {
                    Ok(()) => println!("prompts        {label}: hook placed"),
                    Err(refused) => println!("prompts        {label}: {refused}"),
                }
            }
        }
        // These hooks use build-specific title offsets. `build` was selected
        // from the original executable's hash before it was mapped/patched.
        if build.is_some() {
            larp_hle::modules::gameinput::install_dualsense_triggers();
        }
    }
    // Resolve script controls by action hash so world-space phone/interaction
    // menus can bind Cancel independently of the physical crouch button.
    if let Some(build) = build {
        larp_game::controls::set_resolver(larp_hle::modules::gameinput::semantic_control);
        match unsafe { larp_game::controls::install(&image, build) } {
            Ok(()) => println!("controls       semantic input hooks placed"),
            Err(error) => tracing::warn!(%error, "controls: semantic input hooks unavailable"),
        }
    }
    // Release DualSense adaptive triggers and stop pad rumble if `run` returns
    // normally or unwinds after startup.
    struct PadReleaseGuard;
    impl Drop for PadReleaseGuard {
        fn drop(&mut self) {
            larp_hle::modules::gameinput::shutdown();
        }
    }
    let _pad_release = PadReleaseGuard;
    // Which processors title threads run on, before anything starts one.
    larp_hle::modules::xmem::reserve_low4g_cushion();
    larp_hle::modules::placement::start();
    // The settings file before the hooks that read it.
    larp_hle::settings::load(larp_hle::runtime::title().settings_file());
    larp_hle::settings::recommend::offer();
    // SAFETY: mapped original-hash-verified image, before any title thread or
    // settings apply can install the presentation cap as a simulation step.
    unsafe { crate::timing::install(&hash, image.base())? };
    // All native settings and layer features share this resource reset fence.
    unsafe { crate::frame_reset::install(&hash, image.base())? };
    let series_s = matches!(console, Console::SeriesS);
    let requested_output = larp_hle::settings::requested_resolution();
    let initial_output =
        requested_output.unwrap_or(if series_s { (1920, 1080) } else { (3840, 2160) });
    if larp_hle::settings::live_output_size(initial_output) {
        // Install before the one-shot budget patches; no title thread exists yet.
        unsafe { crate::resolution::install(&hash, image.base(), initial_output)? };
    }
    if let Some(res) = requested_output {
        if u64::from(res.0) * 9 != u64::from(res.1) * 16 {
            let legacy = if larp_hle::modules::d3d12x::virtual_hud() {
                anyhow::ensure!(!series_s, "experimental virtual HUD requires Series X");
                let size = larp_hle::modules::d3d12x::selected_virtual_size(res)
                    .context("HUD dimensions exceed supported texture limits")?;
                crate::hud_virtual::install(image.base(), &hash, &original, res)?;
                size
            } else {
                (3840, 2160)
            };
            // SAFETY: the mapped image is live and no title thread has started.
            if !crate::resolution::installed() {
                unsafe {
                    crate::hooks::ultrawide_output(&hash, image.base(), series_s, res, legacy)?
                };
            }
            larp_core::NATIVE_OUTPUT.store(res);
            println!("resolution     native SDR display mode {}x{}", res.0, res.1);
        } else if !crate::resolution::installed() {
            // SAFETY: the mapped image is live; no title threads have started.
            unsafe { crate::hooks::ui_pool_for_resolution(&hash, image.base(), series_s, res)? };
        }
    } else if matches!(console, Console::SeriesS) {
        larp_hle::modules::d3d12x::set_default_present_cap(1920, 1080);
    }
    drop(original);
    larp_loader::report_crashes();
    larp_loader::log_crashes_to(temp.with_file_name("crashes.log"));
    larp_hle::modules::kernel::report_host_aborts();
    larp_hle::runtime::use_console_timers();
    // Every thread's stack when the title stops for good (the stall observer).
    larp_hle::modules::d3d12x::stacks_at_stall(larp_loader::dump_stacks);
    #[cfg(feature = "diagnostics")]
    diagnostics();
    // Before any hook: it aims the title's instructions at moved arrays, and a detour's copy of some would not follow.
    let async_compute = larp_hle::settings::async_compute_at_start(&settings);
    let workers = crate::subrender::selected_recording_workers(
        &hash,
        larp_hle::settings::recording_workers_at_start(&settings),
        async_compute,
    );
    crate::subrender::configure_async_compute(&hash, image.base(), async_compute, workers)
        .map_err(anyhow::Error::msg)?;
    crate::subrender::recording_threads(&hash, image.base(), workers);
    bvh_builder(&image, &hash)?;
    crate::hooks::constant_uploads(&hash, image.base());
    crate::hooks::fence_wait(&hash, image.base());
    crate::hooks::audio_mix_unlock(&hash, image.base());
    crate::hooks::spatial_audio_init(&hash, image.base());
    crate::hooks::range_allocator(&hash, image.base());
    crate::hooks::capacities(&hash, image.base());
    crate::pieces::install(&hash, image.base()).map_err(anyhow::Error::msg)?;
    crate::hooks::stream_pager(&hash, image.base(), stream_budget.map(|mb| mb << 20))
        .map_err(anyhow::Error::msg)?;
    crate::mips::install(&hash, image.base()).map_err(anyhow::Error::msg)?;
    crate::hooks::streamed_final(&hash, image.base());
    crate::hooks::render_phases(&hash, image.base());
    crate::hooks::render_phases_create(&hash, image.base());
    crate::hooks::reflex(&hash, image.base());
    crate::hooks::global_tables(&hash, image.base());
    crate::hooks::descriptor_tables(&hash, image.base());
    crate::hooks::wcheap_final(&hash, image.base());
    dlss(&hash, &image)?;
    if crate::resolution::installed()
        && let Some(mode) = larp_game::hooks::hooks(&hash).and_then(|hooks| hooks.upscaler_mode)
        && crate::hooks::frame_reset_for_hud(image.base(), &mode)
    {
        crate::resolution::configure_live(image.base(), image.base() + mode.reset_request);
    }
    if larp_hle::modules::d3d12x::virtual_hud()
        && let Some(mode) = larp_game::hooks::hooks(&hash).and_then(|hooks| hooks.upscaler_mode)
        && let Some(output) = larp_core::NATIVE_OUTPUT.get()
        && crate::hooks::frame_reset_for_hud(image.base(), &mode)
    {
        crate::hud_virtual::configure_live(image.base(), image.base() + mode.reset_request, output);
    }
    crate::hooks::view_pool_free(&hash, image.base());
    crate::hooks::stream_band_choice(&hash, image.base());
    crate::hooks::settings(&hash, image.base());
    crate::hooks::lod_scale(&hash, image.base());
    crate::hooks::population(&hash, image.base());
    crate::hooks::first_person(&hash, image.base());
    crate::hooks::turn_limit(&hash, image.base());
    crate::hooks::rain_height_range(&hash, image.base());
    // The mouse on the world map (build 1.0.2.1 only), before the title runs.
    // SAFETY: the mapped title image; no title thread runs yet.
    unsafe { larp_hle::mapmouse::install(image.base()) };
    crate::copyback::install(&hash, image.base()).map_err(anyhow::Error::msg)?;
    #[cfg(feature = "diagnostics")]
    crate::hooks::mip_counts(&hash, image.base());
    #[cfg(feature = "diagnostics")]
    crate::hooks::speech(&hash, image.base());
    crate::hooks::video_planes(&hash, image.base());
    crate::heap_events::heap_events(&hash, image.base());
    crate::tintfix::install(&hash, image.base());
    // SAFETY: the mapped title image; no title thread runs yet. Failure aborts
    // startup so a partly installed weather bundle is never executed.
    unsafe { crate::weather::install(&hash, image.base(), image.info().size_of_image as usize) }
        .map_err(anyhow::Error::msg)?;
    // Direct 1:1 mouse camera (`LARP_MOUSE_CAMERA=direct`), before the title runs.
    // SAFETY: the mapped title image; no title thread runs yet.
    unsafe { larp_hle::mousehook::install(image.base()) };
    // Keyboard driving and the vehicle camera auto-center switch (both opt-in).
    // SAFETY: the mapped title image; no title thread runs yet.
    unsafe { larp_hle::vehicle::install(&hash, image.base()) };
    // SAFETY: the verified mapped image; no title thread runs yet.
    unsafe {
        larp_hle::fov::install(&hash, image.base());
        larp_hle::screenfx::install(&hash, image.base());
    }
    let late = LateDlls {
        host: resolver.host.clone(),
        title_dir: title_dir.to_owned(),
        cache_dir: images,
        policy,
        mapped: std::sync::Mutex::new(dlls.clone()),
        lock: LoaderLock::default(),
    };
    larp_hle::runtime::set_title_dll_loader(Box::new(move |file| {
        late.load(file, show).map_err(|e| format!("{e:#}"))
    }));
    // Join the watchdog before releasing the mapped image, also on error/unwind.
    let title_watchdog = quiet_title_watchdog(image.base(), &original_hash);
    // Start only in a host-identified build with a successfully installed game
    // tick hook. This lifetime is released before the mapped image on all exits.
    let _trainer = if build.is_some() && crate::hooks::trainer_tick_available() {
        let directory =
            cfg.data_subdir(&format!("{:08X}/trainer", larp_hle::runtime::title().id))?;
        // SAFETY: the original-hash-verified title image is mapped; title
        // threads have not started, and _trainer drops before image.
        match unsafe { larp_trainer::Runtime::start(image.base(), &directory) } {
            Ok(runtime) => {
                println!(
                    "trainer        enabled; {} opens modifications, F10 opens settings; {}",
                    larp_trainer::open_key(),
                    directory.display()
                );
                Some(runtime)
            }
            Err(error) => {
                tracing::warn!(%error, "trainer unavailable");
                None
            }
        }
    } else {
        None
    };
    // Game audio recognition runs outside title/render threads. Its data pack
    // lives beside the trainer's saved data (under this title's id) and is
    // optional for launching the game. The F10 "Game subtitles" option gates
    // it through LARP_SUBTITLES, on by default.
    let subtitles_requested = larp_core::switch::asked("LARP_SUBTITLES").unwrap_or(true);
    // Environment wins (backwards compatible); else the F10 Subtitle
    // language choice saved in settings.ini; else `auto`, which follows the
    // layer's own language so a Chinese game shows Chinese subtitles.
    let subtitle_choice = std::env::var("LARP_SUBTITLE_LANGUAGE")
        .ok()
        .or_else(|| larp_hle::settings::layer_value(&settings, "game_subtitle_language"))
        .unwrap_or_else(|| "auto".to_owned());
    let (subtitle_language, subtitle_single) = resolve_subtitle_language(&subtitle_choice);
    // The rest of the subtitle look is live; seed it from the file so the
    // first cue already obeys it, before F10 is opened.
    let bilingual = matches!(
        larp_hle::settings::layer_value(&settings, "game_subtitle_bilingual").as_deref(),
        Some("on")
    );
    let background = larp_hle::settings::layer_value(&settings, "game_subtitle_background")
        .is_none_or(|value| value.trim() != "off");
    let backdrop = larp_hle::settings::layer_value(&settings, "game_subtitle_backdrop")
        .and_then(|value| {
            let text = value.trim();
            let text = text.strip_suffix('%').unwrap_or(text);
            text.parse::<f32>().ok().map(|v| {
                if value.trim().ends_with('%') {
                    v / 100.0
                } else {
                    v
                }
            })
        })
        .unwrap_or(0.85);
    // Speaker labels, the upper band, band geometry and lyric style come
    // from the saved F10 keys (or their LARP_SUBTITLE_* overrides).
    larp_hle::settings::apply_subtitle_layout(&settings);
    larp_gpu::overlay::set_game_subtitle_look(larp_gpu::overlay::GameSubtitleLook {
        single: subtitle_single,
        bilingual,
        background,
        background_opacity: backdrop,
        ..larp_gpu::overlay::game_subtitle_look()
    });
    let subtitles_dir = cfg
        .data_dir
        .join(format!("{:08X}/subtitles", larp_hle::runtime::title().id));
    let mut subtitles = if !subtitles_requested {
        println!("subtitles      off (F10 Game subtitles = off)");
        None
    } else {
        match crate::localization::SubtitleCapture::start(&subtitles_dir, &subtitle_language) {
            Ok(capture) => capture,
            Err(error) => {
                tracing::warn!(%error, "LocalizationPlus unavailable; continuing without game subtitles");
                None
            }
        }
    };
    // SAFETY: imports are bound; from here on we run title code.
    let main = unsafe {
        image
            .clone()
            .spawn_main(dlls, larp_hle::modules::placement::title_thread)?
    };
    let code = main
        .join()
        .map_err(|_| anyhow::anyhow!("title main thread panicked"))??;
    if let Some(capture) = &mut subtitles {
        capture.stop();
    }
    drop(title_watchdog);
    println!("title exited with {code}");
    Ok(())
}

/// The resource pack a subtitle language choice opens, and which single line
/// a cue shows. `auto` follows the layer's own language, so a Chinese game
/// reads Chinese subtitles without being told.
fn resolve_subtitle_language(choice: &str) -> (&'static str, larp_gpu::overlay::SubtitleText) {
    use larp_gpu::overlay::SubtitleText;
    match choice.trim() {
        "original" => ("zh-Hans", SubtitleText::Original),
        "zh-Hant" => ("zh-Hant", SubtitleText::Translation),
        "zh-Hans" => ("zh-Hans", SubtitleText::Translation),
        // `auto`, and anything unrecognised: the layer's language when it is
        // Traditional Chinese, else Simplified.
        _ => {
            let tag = larp_core::i18n::language();
            if matches!(tag, "zh-TW" | "zh-HK" | "zh-Hant") {
                ("zh-Hant", SubtitleText::Translation)
            } else {
                ("zh-Hans", SubtitleText::Translation)
            }
        }
    }
}

/// The folder compiled pipelines are kept in: `LARP_PIPELINE_CACHE_DIR`,
/// else `pipeline_cache_dir` of the title's settings file (read here, before
/// the title starts), else the cache's `pipelines`. A folder asked for that
/// is inside the source tree or cannot be made is said once, and the
/// cache's is used.
fn pipelines_dir(cfg: &larp_core::Config, settings: &Path) -> Result<std::path::PathBuf> {
    use larp_core::config::{PipelinesFrom, cache_dir_at, pipelines_override};
    let setting = larp_hle::settings::layer_value(settings, "pipeline_cache_dir");
    let env = std::env::var_os("LARP_PIPELINE_CACHE_DIR");
    if let Some((dir, from)) = pipelines_override(env.as_deref(), setting.as_deref()) {
        let by = match from {
            PipelinesFrom::Env => "LARP_PIPELINE_CACHE_DIR".to_owned(),
            PipelinesFrom::Settings => {
                larp_core::i18n::format("pipeline.cache.settings_source", &[&settings.display()])
            }
        };
        match cache_dir_at(&dir) {
            Ok(dir) => {
                let fixed = from == PipelinesFrom::Env
                    && pipelines_override(None, setting.as_deref()).is_some();
                let suffix = if fixed {
                    larp_core::i18n::text("pipeline.cache.fixed")
                } else {
                    ""
                };
                println!(
                    "{}",
                    larp_core::i18n::format(
                        "pipeline.cache.location",
                        &[&dir.display(), &by, &suffix]
                    )
                );
                return Ok(dir);
            }
            Err(e) => tracing::warn!(
                "pipeline cache: {} (from {by}) cannot be used ({e:#}); the cache's pipelines folder is used",
                dir.display()
            ),
        }
    }
    cfg.cache_subdir("pipelines")
}

/// Whether warmed graphics pipelines stay resident: `LARP_KEEP_GRAPHICS_PIPELINES`
/// when set, else `keep_graphics_pipelines` in settings.ini. The variable is read
/// trimmed, as `LARP_PRELOAD` is: cmd's `set LARP_KEEP_GRAPHICS_PIPELINES=1 && ...`
/// leaves `1 `, which was read as off with no word. Any value but `0` or `1` is
/// still off, and is now said. With no override, the F10 option's default is off.
fn keep_graphics_pipelines(env: Option<&std::ffi::OsStr>, setting: Option<&str>) -> bool {
    let Some(value) = env else {
        return match setting.map(str::trim) {
            None | Some("default") | Some("off") | Some("0") => false,
            Some("on") | Some("1") => true,
            Some(value) => {
                tracing::warn!(
                    value,
                    "keep_graphics_pipelines: expected default, on, off, 1, or 0"
                );
                false
            }
        };
    };
    match value.to_str().map(str::trim) {
        Some("1") => true,
        Some("0") => false,
        _ => {
            tracing::warn!(
                value = ?value,
                "LARP_KEEP_GRAPHICS_PIPELINES: not 0 or 1, graphics pipelines are not kept resident"
            );
            false
        }
    }
}

#[cfg(test)]
mod pipeline_residency_tests {
    use super::keep_graphics_pipelines;
    use std::ffi::OsStr;

    #[test]
    fn residency_is_off_by_default_and_environment_overrides_the_settings_file() {
        assert!(!keep_graphics_pipelines(None, None));
        assert!(!keep_graphics_pipelines(None, Some("default")));
        assert!(!keep_graphics_pipelines(None, Some("off")));
        assert!(keep_graphics_pipelines(None, Some("on")));
        assert!(keep_graphics_pipelines(None, Some("1")));
        assert!(!keep_graphics_pipelines(None, Some("0")));
        assert!(keep_graphics_pipelines(Some(OsStr::new("1")), Some("off")));
        assert!(!keep_graphics_pipelines(Some(OsStr::new("0")), Some("on")));
        assert!(!keep_graphics_pipelines(
            Some(OsStr::new("invalid")),
            Some("on")
        ));
    }

    #[test]
    fn the_environment_value_is_read_trimmed() {
        // cmd's `set NAME=1 && larp ...` keeps the space before `&&`.
        assert!(keep_graphics_pipelines(Some(OsStr::new("1 ")), None));
        assert!(keep_graphics_pipelines(
            Some(OsStr::new(" 1\t")),
            Some("off")
        ));
        assert!(!keep_graphics_pipelines(Some(OsStr::new("0 ")), Some("on")));
        assert!(!keep_graphics_pipelines(Some(OsStr::new("")), Some("on")));
        assert!(!keep_graphics_pipelines(Some(OsStr::new("11")), None));
    }
}

/// The title's calls into the console's ray-tracing structure builder
/// (`XboxBvhBuilder.dll`) go to `larp_gpu::bvh`, which answers the prebuild with the host's
/// sizes and the build, rehydrate and copy calls with host structures alone (the prebuild with
/// the DLL's own when the host has no ray tracing), and the title's structure memory is the
/// layer's buffers (`crate::hooks::bvh_memory`). Only if all four imports are there and both
/// memory functions are detoured; else no import is touched (a detour placed runs the function
/// as it was), and nothing builds the title's structures.
fn bvh_builder(image: &larp_loader::LoadedImage, hash: &str) -> Result<()> {
    use larp_hle::bvh;
    const DLL: &str = "xboxbvhbuilder";
    const PREBUILD: &str = "?GetRaytracingAccelerationStructurePrebuildInfo@XboxBvhBuilder@@";
    let imports = [
        (PREBUILD, bvh::prebuild as *const () as usize),
        (
            "?BuildRaytracingAccelerationStructureBatched2X@XboxBvhBuilder@@",
            bvh::build as *const () as usize,
        ),
        (
            "?RehydrateRaytracingAccelerationStructureBatched2X@XboxBvhBuilder@@",
            bvh::rehydrate as *const () as usize,
        ),
        (
            "?CopyRaytracingAccelerationStructure@XboxBvhBuilder@@",
            bvh::copy as *const () as usize,
        ),
    ];
    // All four first: one missing, or bound to nothing (the prebuild's is called without host
    // ray tracing), leaves every slot as it was.
    let bound = |symbol: &str| {
        image
            .bound_import(DLL, symbol)
            .is_some_and(|(_, at)| at != 0)
    };
    if let Some((missing, _)) = imports.iter().find(|(symbol, _)| !bound(symbol)) {
        tracing::warn!(
            "hook: none for the ray-tracing structure builder: no bound import {missing}"
        );
        return Ok(());
    }
    if !crate::hooks::bvh_memory(hash, image.base()) {
        tracing::warn!(
            "hook: none for the ray-tracing structure builder: its structure memory's functions are not detoured"
        );
        return Ok(());
    }
    let mut console_prebuild = 0;
    for (symbol, entry) in imports {
        let original = image.hook_import(DLL, symbol, entry)?;
        if symbol == PREBUILD {
            console_prebuild = original.unwrap_or(0);
        }
        tracing::debug!("hook: {symbol} (host ray tracing)");
    }
    bvh::now_hooked(console_prebuild);
    Ok(())
}

/// Unless `LARP_UPSCALER=off` (or `0`): the title's FidelityFX upscaler is answered
/// by DLSS, FSR or DittoSR (`larp_gpu::dlss`, `larp_gpu::fsr`): the four
/// FidelityFX imports go to the layer and the title's upscaler pick is
/// detoured to the FidelityFX path. Everything is checked first (the build's
/// hooks, the imports, NGX, AMD's runtime and DittoSR's on the host device);
/// each one missing is said, and with none the title is left as it is.
fn dlss(hash: &str, image: &larp_loader::LoadedImage) -> Result<()> {
    use larp_hle::dlss;
    const DLL: &str = "amd_fidelityfx_loader_xbox";
    let mode = larp_game::hooks::hooks(hash).and_then(|h| h.upscaler_mode);
    if !dlss::wanted() {
        if let Some(mode) = mode {
            crate::hooks::upscaler_mode_pick_only(image.base(), &mode);
        }
        return Ok(());
    }
    let not_used = |why: &str| {
        println!("dlss           not used: {why}");
        dlss::not_used(why);
        if let Some(mode) = mode {
            crate::hooks::upscaler_mode_pick_only(image.base(), &mode);
        }
    };
    let Some(mode) = mode else {
        println!("dlss           not used: no hooks for this build (the upscaler's pick)");
        dlss::not_used("no hooks for this build (the upscaler's pick)");
        return Ok(());
    };
    let imports = [
        (
            "ffxCreateContext",
            dlss::create_context as *const () as usize,
        ),
        (
            "ffxDestroyContext",
            dlss::destroy_context as *const () as usize,
        ),
        ("ffxDispatch", dlss::dispatch as *const () as usize),
        ("ffxQuery", dlss::query as *const () as usize),
    ];
    if let Some((missing, _)) = imports
        .iter()
        .find(|(symbol, _)| image.bound_import(DLL, symbol).is_none())
    {
        not_used(&format!("no import {missing}"));
        return Ok(());
    }
    // Each upscaler readied by itself: one missing leaves the other.
    let mut ready = false;
    let (amd, ditto) = (larp_hle::ffx::Library::Amd, larp_hle::ffx::Library::Ditto);
    for (upscaler, name, prepared) in [
        (dlss::DLSS, "DLSS", dlss::prepare()),
        (dlss::FSR, "FSR", larp_hle::fsr::prepare(amd)),
        (dlss::DITTO, "DittoSR", larp_hle::fsr::prepare(ditto)),
    ] {
        match prepared {
            Ok(line) => {
                println!("dlss           {name}: {line}");
                ready = true;
            }
            Err(why) => {
                println!("dlss           {name} not there: {why}");
                dlss::missing(upscaler, &why);
            }
        }
    }
    if !ready {
        not_used("neither DLSS, FSR nor DittoSR is there");
        // #4191: frame generation goes by the layer's upscaler, and the menu
        // still takes it; said here, with what an UPDATE package alone lacks.
        println!(
            "dlss           no frame generation in this run either: it goes by the layer's upscaler"
        );
        if let Some(hint) = std::env::current_exe()
            .ok()
            .as_deref()
            .and_then(Path::parent)
            .and_then(runtimes_hint)
        {
            println!("dlss           {hint}");
        }
        return Ok(());
    }
    // The imports first: only the FidelityFX path calls them, and it is not
    // taken until the pick is detoured. The console's FidelityFX code is
    // never called.
    for (symbol, entry) in imports {
        image.hook_import(DLL, symbol, entry)?;
        tracing::debug!("hook: {symbol} (LARP_UPSCALER)");
    }
    if crate::hooks::upscaler_mode(image.base(), &mode) {
        // Frame generation goes by the upscaler dispatch's inputs.
        crate::hooks::camera_source(hash, image.base());
        // Each generator's answer: NGX's where DLSS's prepare made it
        // ready, AMD's where its runtime loads (`larp_hle::ffx::prepare`).
        for line in larp_hle::dlssfg::prepare() {
            println!("dlss           {line}");
        }
        let data_dir = larp_hle::runtime::title()
            .settings_file()
            .parent()
            .and_then(|p| p.parent())
            .and_then(|p| p.parent())
            .map(std::path::Path::to_path_buf);
        println!(
            "dlss 5         {}",
            larp_hle::dlssnr::prepare(data_dir.as_deref())
        );
    }
    Ok(())
}

/// What to say where neither the `fsr` nor the `dlss` folder is in
/// `exe_dir` (larp.exe's): an UPDATE package extracted into a new folder
/// has neither, and then no upscaler or frame generation of the layer's.
fn runtimes_hint(exe_dir: &Path) -> Option<&'static str> {
    (!exe_dir.join("fsr").is_dir() && !exe_dir.join("dlss").is_dir()).then_some(
        "neither an fsr nor a dlss folder is beside larp.exe: the FULL package carries both, the UPDATE package neither (it goes over a FULL install)",
    )
}

#[cfg(test)]
mod runtimes_hint_tests {
    /// #4191: the UPDATE package alone has no `fsr` folder.
    #[test]
    fn the_hint_is_given_only_where_both_folders_are_missing() {
        let dir = std::env::temp_dir().join(format!("larp-runtimes-hint-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        assert!(super::runtimes_hint(&dir).is_some());
        std::fs::create_dir_all(dir.join("fsr")).unwrap();
        assert!(super::runtimes_hint(&dir).is_none());
        let _ = std::fs::remove_dir_all(&dir);
    }
}

/// The debugging aids (README): scheduled stack dumps.
#[cfg(feature = "diagnostics")]
fn diagnostics() {
    larp_loader::dump_stacks_on_schedule();
    larp_hle::modules::audio::timing_probe();
}

/// DLLs the host or our runtime provide are never taken from the title.
fn title_dll(host: &larp_hle::HostPolicy, dll: &str) -> bool {
    !host.allows(dll) && !larp_hle::registry().iter().any(|m| m.serves(dll))
}

/// Title DLLs the title loads itself (`LoadLibrary`) that nothing imports,
/// e.g. The title's upscaler behind its FidelityFX loader.
struct LateDlls {
    host: larp_hle::HostPolicy,
    title_dir: std::path::PathBuf,
    cache_dir: std::path::PathBuf,
    policy: larp_loader::UnimplementedPolicy,
    /// Every title DLL mapped so far, to bind new ones against.
    mapped: std::sync::Mutex<Vec<(String, larp_loader::LoadedImage)>>,
    lock: LoaderLock,
}

impl LateDlls {
    /// Every `LoadLibrary` of the title comes here first. Returns a title
    /// image called `file`, mapping it and the title DLLs it needs first,
    /// binding them and running their `DllMain` on the calling thread, as
    /// the Windows loader would; `None` if `file` is no title image.
    fn load(
        &self,
        file: &str,
        show: impl Fn(&str, larp_loader::BindReport),
    ) -> Result<Option<usize>> {
        use larp_hle::runtime::{forget_image, image_named, set_image_path};
        // Waits while another thread initialises a DLL; a `DllMain` that
        // loads another DLL re-enters.
        self.lock.hold(|| {
            if let Some(base) = image_named(file) {
                return Ok(Some(base));
            }
            let new = {
                let mut mapped = self.mapped.lock().unwrap_or_else(|e| e.into_inner());
                let wanted = |dll: &str| title_dll(&self.host, dll) && image_named(dll).is_none();
                let new =
                    larp_loader::load_title_dll(file, &self.title_dir, &self.cache_dir, &wanted)?;
                let hle = larp_hle::HleResolver::new(self.host.clone());
                let old = larp_loader::WithTitleDlls {
                    inner: &hle,
                    dlls: &mapped,
                };
                let resolver = larp_loader::WithTitleDlls {
                    inner: &old,
                    dlls: &new,
                };
                // As at startup: Bink imports of DLLs loaded later too.
                let resolver = larp_hle::modules::bink::SkipMovies { inner: &resolver };
                for (name, dll) in &new {
                    println!(
                        "title dll      {name} at {:#x} (loaded by the title)",
                        dll.base()
                    );
                    show(name, dll.bind_imports(&resolver, self.policy)?);
                    set_image_path(dll.base(), &self.title_dir.join(name));
                }
                // Visible before their `DllMain`s run, which may load more.
                mapped.extend(new.iter().cloned());
                new
            };
            let failed = new.iter().enumerate().find_map(|(i, (name, dll))| {
                // SAFETY: bound above, dependencies attached first.
                let attached = unsafe { dll.attach() };
                attached
                    .err()
                    .map(|e| (i, e.context(format!("attaching {name}"))))
            });
            let Some((i, error)) = failed else {
                return Ok(new.last().map(|(_, dll)| dll.base()));
            };
            // As `LoadLibrary` does when a `DllMain` fails: detach what this
            // load attached (the failed one too) and unmap all of it.
            let bases: Vec<_> = new.iter().map(|(_, d)| d.base()).collect();
            self.mapped
                .lock()
                .unwrap_or_else(|e| e.into_inner())
                .retain(|(_, d)| !bases.contains(&d.base()));
            for (_, done) in new[..=i].iter().rev() {
                // SAFETY: attached (or failing to) on this thread just now.
                unsafe { done.detach() };
            }
            for (_, dll) in new {
                forget_image(dll.base());
                // SAFETY: detached, and no title code holds it yet.
                unsafe { dll.unload() };
            }
            Err(error)
        })
    }
}

/// The Windows loader lock's shape: one thread at a time, re-entered by
/// the thread that holds it.
#[derive(Default)]
struct LoaderLock {
    owner: std::sync::Mutex<(Option<std::thread::ThreadId>, usize)>,
    free: std::sync::Condvar,
}

impl LoaderLock {
    fn hold<T>(&self, f: impl FnOnce() -> T) -> T {
        let me = std::thread::current().id();
        let lock = || self.owner.lock().unwrap_or_else(|e| e.into_inner());
        {
            let mut owner = lock();
            while owner.0.is_some_and(|o| o != me) {
                owner = self.free.wait(owner).unwrap_or_else(|e| e.into_inner());
            }
            *owner = (Some(me), owner.1 + 1);
        }
        // Released on every path out of `hold`, including a panicking `f`:
        // otherwise a panic inside a DLL load leaves the count at 1 and the
        // owner at a dead thread, and every later `hold` waits forever.
        struct Release<'a>(&'a LoaderLock);
        impl Drop for Release<'_> {
            fn drop(&mut self) {
                let mut owner = self.0.owner.lock().unwrap_or_else(|e| e.into_inner());
                owner.1 -= 1;
                if owner.1 == 0 {
                    owner.0 = None;
                    self.0.free.notify_one();
                }
            }
        }
        let _release = Release(self);
        f()
    }
}

#[cfg(test)]
mod loader_lock_tests {
    use super::LoaderLock;
    use std::sync::atomic::{AtomicUsize, Ordering};
    use std::sync::{Arc, mpsc};
    use std::time::Duration;

    #[test]
    fn nested_unwind_releases_only_its_own_recursion_level() {
        let lock = LoaderLock::default();
        lock.hold(|| {
            let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                lock.hold(|| panic!("nested DLL load failed"));
            }));
            assert!(result.is_err());
            assert_eq!(lock.owner.lock().unwrap().1, 1);
            assert_eq!(lock.hold(|| 42), 42);
        });
        let owner = lock.owner.lock().unwrap();
        assert_eq!(*owner, (None, 0));
    }

    /// A panicking closure inside `hold` must not leak the lock: later
    /// `hold`s from other threads must still get in (pre-fix they hang,
    /// because the owner stays `Some(dead thread)` and the count at 1).
    #[test]
    fn hold_releases_the_lock_when_the_closure_panics() {
        let lock = Arc::new(LoaderLock::default());
        let panicked = {
            let lock = lock.clone();
            let result = std::thread::spawn(move || {
                std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                    lock.hold(|| panic!("dll load failed"))
                }))
            })
            .join()
            .expect("the worker thread itself must not panic");
            result
        };
        assert!(panicked.is_err(), "the panic must propagate out of hold");

        let counter = Arc::new(AtomicUsize::new(0));
        let (tx, rx) = mpsc::channel();
        let worker = {
            let lock = lock.clone();
            let counter = counter.clone();
            std::thread::spawn(move || {
                lock.hold(|| {
                    counter.fetch_add(1, Ordering::SeqCst);
                });
                let _ = tx.send(());
            })
        };
        // Fail rather than hang if the lock leaked.
        assert!(
            rx.recv_timeout(Duration::from_secs(2)).is_ok(),
            "hold() deadlocked after a panicking load"
        );
        assert_eq!(counter.load(Ordering::SeqCst), 1);
        let _ = worker.join();
    }
}

/// What `LARP_PROMPTS` asks for.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum PromptsAsked {
    /// `auto`, and unset, empty or unknown: chosen at start.
    Auto,
    /// `xbox`: the title's own prompts.
    Xbox,
    /// A forced PlayStation, Nintendo or keyboard prompt style.
    Forced(larp_game::prompts::Style),
}

/// `LARP_PROMPTS`, as [`larp_core::switch::word`] reads it.
fn prompts_asked(value: Option<&std::ffi::OsStr>) -> PromptsAsked {
    use larp_game::prompts::Style;
    let words = [
        "auto",
        "playstation",
        "ps",
        "dualsense",
        "nintendo",
        "switch",
        "switch-pro",
        "keys",
        "keycaps",
        "keyboard",
        "kb",
        "xbox",
    ];
    match larp_core::switch::word_in("LARP_PROMPTS", value, &words) {
        Some("xbox") => PromptsAsked::Xbox,
        Some("playstation" | "ps" | "dualsense") => PromptsAsked::Forced(Style::PlayStation),
        Some("nintendo" | "switch" | "switch-pro") => PromptsAsked::Forced(Style::Nintendo),
        Some("keys" | "keycaps" | "keyboard" | "kb") => PromptsAsked::Forced(Style::KeyCaps),
        _ => PromptsAsked::Auto,
    }
}

/// The prompt style `LARP_PROMPTS=auto` picks, once at start: key caps when
/// a live keyboard palette in auto/mnk mode, with native controller icons
/// retained for input switching. PlayStation symbols are chosen at startup.
fn auto_prompt_style() -> Option<larp_game::prompts::Style> {
    use larp_hle::modules::gameinput::{self, mouse::ControlsMode};
    let mode = gameinput::mouse::controls_mode();
    let style = pick_prompt_style(
        mode,
        gameinput::playstation_pad_present,
        gameinput::xinput_pad_present,
    );
    tracing::info!(
        controls = match mode {
            ControlsMode::Mnk => "mnk",
            ControlsMode::Pad => "pad",
            ControlsMode::Auto => "auto",
        },
        style = match style {
            Some(larp_game::prompts::Style::KeyCaps) => "key caps",
            Some(larp_game::prompts::Style::KeyCapsPlayStation) => "key caps / PlayStation",
            Some(larp_game::prompts::Style::PlayStation) => "PlayStation",
            Some(larp_game::prompts::Style::Nintendo) => "Nintendo",
            None => "Xbox",
        },
        "prompts: LARP_PROMPTS=auto picked the button style"
    );
    style
}

/// [`auto_prompt_style`]'s choice; XInput presence does not gate the live palette.
fn pick_prompt_style(
    mode: larp_hle::modules::gameinput::mouse::ControlsMode,
    playstation_pad: impl FnOnce() -> bool,
    _xinput_pad: impl FnOnce() -> bool,
) -> Option<larp_game::prompts::Style> {
    use larp_game::prompts::Style;
    use larp_hle::modules::gameinput::mouse::ControlsMode;
    if mode == ControlsMode::Mnk {
        Some(Style::KeyCaps)
    } else if playstation_pad() {
        Some(if mode == ControlsMode::Pad {
            Style::PlayStation
        } else {
            Style::KeyCapsPlayStation
        })
    } else if mode == ControlsMode::Pad {
        None
    } else {
        Some(Style::KeyCaps)
    }
}

#[cfg(test)]
mod prompt_style_tests {
    use super::{PromptsAsked, pick_prompt_style, prompts_asked};
    use larp_game::prompts::Style;
    use larp_hle::modules::gameinput::mouse::ControlsMode;
    use std::ffi::OsStr;

    #[test]
    fn prompts_variable_maps_each_word_to_its_style() {
        let asked = |v: &str| prompts_asked(Some(OsStr::new(v)));
        assert_eq!(prompts_asked(None), PromptsAsked::Auto, "unset");
        assert_eq!(asked("auto"), PromptsAsked::Auto);
        assert_eq!(asked("xbox"), PromptsAsked::Xbox);
        for v in ["playstation", "ps", "dualsense", " PS "] {
            assert_eq!(asked(v), PromptsAsked::Forced(Style::PlayStation), "{v:?}");
        }
        for v in ["keys", "keycaps", "keyboard", "kb", "Keys\r"] {
            assert_eq!(asked(v), PromptsAsked::Forced(Style::KeyCaps), "{v:?}");
        }
        for v in ["nintendo", "switch", "switch-pro"] {
            assert_eq!(asked(v), PromptsAsked::Forced(Style::Nintendo), "{v:?}");
        }
    }

    #[test]
    fn prompts_variable_reads_empty_and_unknown_as_auto() {
        for v in ["", "key", "playstation5", "1"] {
            let asked = prompts_asked(Some(OsStr::new(v)));
            assert_eq!(asked, PromptsAsked::Auto, "{v:?}");
        }
    }

    #[test]
    fn mouse_and_keyboard_asked_for_shows_key_caps_even_with_pads() {
        assert_eq!(
            pick_prompt_style(ControlsMode::Mnk, || true, || true),
            Some(Style::KeyCaps)
        );
    }

    #[test]
    fn playstation_pad_shows_playstation_symbols() {
        assert_eq!(
            pick_prompt_style(ControlsMode::Auto, || true, || false),
            Some(Style::KeyCapsPlayStation)
        );
        assert_eq!(
            pick_prompt_style(ControlsMode::Pad, || true, || false),
            Some(Style::PlayStation)
        );
    }

    #[test]
    fn xbox_pad_or_pad_mode_keeps_xbox_prompts() {
        assert_eq!(
            pick_prompt_style(ControlsMode::Auto, || false, || true),
            Some(Style::KeyCaps)
        );
        assert_eq!(
            pick_prompt_style(ControlsMode::Pad, || false, || false),
            None
        );
    }

    #[test]
    fn no_controller_shows_key_caps() {
        assert_eq!(
            pick_prompt_style(ControlsMode::Auto, || false, || false),
            Some(Style::KeyCaps)
        );
    }

    #[test]
    fn mnk_never_asks_about_pads() {
        let style = pick_prompt_style(
            ControlsMode::Mnk,
            || panic!("PlayStation check asked"),
            || panic!("XInput check asked"),
        );
        assert_eq!(style, Some(Style::KeyCaps));
    }
}

/// The start options chosen in the settings menu (its own file beside the
/// title's settings file, `larp_hle::settings`): each variable the
/// environment does not set is set from it, each budget the command line
/// does not give is taken from it. The caller supplies the NVIDIA shader
/// heap before this runs. Run before the advisor, mods and title read them.
pub fn menu_choices(
    exe: &Path,
    stream: Option<u64>,
    card: Option<u64>,
) -> (Option<u64>, Option<u64>) {
    let Ok(cfg) = larp_core::Config::load() else {
        return (stream, card);
    };
    let title_dir = exe.parent().unwrap_or(Path::new("."));
    let manifest =
        std::fs::read_to_string(title_dir.join("MicrosoftGame.config")).unwrap_or_default();
    let title = larp_hle::runtime::Title::from_manifest(&manifest);
    let Ok(storage) = cfg.data_subdir(&format!("{:08X}/storage", title.id)) else {
        return (stream, card);
    };
    let settings = storage.with_file_name("settings.ini");
    // The layer's own menu keeps its choices in `menu_style.ini`, beside the
    // title's settings file; the settings page (`larp_game::settings`) writes
    // its rows into that file itself. The DLSS model rows are on both, with
    // one key each, so either can have set one: the menu's file wins, then the
    // page's, and the environment over both.
    let value = |key: &str| {
        let menu = larp_hle::settings::menu_value(&settings, key);
        match key {
            "dlss_preset" | "dlss_rr_preset" | "fg_preset" => menu
                .or_else(|| larp_hle::settings::layer_value(&settings, key)),
            _ => menu,
        }
    };
    let vars: &[(&str, &'static str, fn(&str) -> Option<&'static str>)] = &[
        ("prompts", "LARP_PROMPTS", |v| match v {
            "xbox" => Some("xbox"),
            "playstation" => Some("playstation"),
            "keys" => Some("keys"),
            _ => None,
        }),
        ("ds_triggers", "LARP_DS_TRIGGERS", |v| match v {
            "0" => Some("0"),
            "1" => Some("1"),
            _ => None,
        }),
        (
            "ds_trigger_strength",
            "LARP_DS_TRIGGER_STRENGTH",
            |v| match v {
                "medium" => Some("medium"),
                "weak" => Some("weak"),
                "off" => Some("off"),
                _ => None,
            },
        ),
        ("ds_lightbar", "LARP_DS_LIGHTBAR", |v| match v {
            "off" => Some("off"),
            "blue" => Some("blue"),
            "red" => Some("red"),
            "amber" => Some("amber"),
            "magenta" => Some("magenta"),
            "white" => Some("white"),
            _ => None,
        }),
        ("ds_haptics", "LARP_DS_HAPTICS", |v| match v {
            "0" => Some("0"),
            "1" => Some("1"),
            _ => None,
        }),
        ("haptics_gain", "LARP_HAPTICS_GAIN_DB", |v| match v {
            "0" => Some("0"),
            "4" => Some("4"),
            "6" => Some("6"),
            "8" => Some("8"),
            "10" => Some("10"),
            "12" => Some("12"),
            "14" => Some("14"),
            _ => None,
        }),
        ("mfg_unlocker", "LARP_MFG_UNLOCKER", |v| {
            (v == "1").then_some("1")
        }),
        ("dlss_preset", "LARP_DLSS_PRESET", dlss_preset_from_menu),
        (
            "dlss_rr_preset",
            "LARP_DLSS_RR_PRESET",
            dlss_rr_preset_from_menu,
        ),
        ("fg_preset", "LARP_FG_PRESET", fg_preset_from_menu),
        ("sr_backend", "LARP_SR_BACKEND", sr_backend_from_menu),
        ("fg_backend", "LARP_FG_BACKEND", fg_backend_from_menu),
        ("perf_overlay", "LARP_PERF_OVERLAY", |v| match v {
            "mini" => Some("mini"),
            "1" | "medium" => Some("medium"),
            _ => None,
        }),
        ("advisor", "LARP_NO_ADVISOR", |v| (v == "0").then_some("1")),
        ("stretch", "LARP_STRETCH", |v| (v == "1").then_some("1")),
        ("display_mode", "LARP_DISPLAY_MODE", |v| match v {
            "windowed" => Some("windowed"),
            "borderless" => Some("borderless"),
            "exclusive" | "fullscreen" => Some("exclusive"),
            _ => None,
        }),
        ("panel_corner", "LARP_PANEL_CORNER", |v| match v {
            "top-right" => Some("top-right"),
            "bottom-left" => Some("bottom-left"),
            "bottom-right" => Some("bottom-right"),
            _ => None,
        }),
        ("panel_opacity", "LARP_PANEL_OPACITY", |v| match v {
            "0" => Some("0"),
            "25" => Some("25"),
            "75" => Some("75"),
            "100" => Some("100"),
            _ => None,
        }),
        ("panel_small_detail", "LARP_PANEL_SMALL_DETAIL", |v| {
            (v == "0").then_some("0")
        }),
        ("panel_scale", "LARP_PANEL_SCALE", |v| match v {
            "50" => Some("50"),
            "60" => Some("60"),
            "70" => Some("70"),
            "80" => Some("80"),
            "90" => Some("90"),
            "110" => Some("110"),
            "120" => Some("120"),
            "130" => Some("130"),
            "140" => Some("140"),
            "150" => Some("150"),
            _ => None,
        }),
        ("panel_color", "LARP_PANEL_COLOR", |v| match v {
            "plum" => Some("plum"),
            "graphite" => Some("graphite"),
            "navy" => Some("navy"),
            "petrol" => Some("petrol"),
            "forest" => Some("forest"),
            "wine" => Some("wine"),
            "violet" => Some("violet"),
            "brown" => Some("brown"),
            "midnight" => Some("midnight"),
            _ => None,
        }),
    ];
    for (key, var, to) in vars {
        if std::env::var_os(var).is_some() {
            continue;
        }
        if let Some(to) = value(key).as_deref().and_then(to) {
            // SAFETY: at the start, before any thread of ours reads the environment.
            unsafe { std::env::set_var(var, to) };
            larp_hle::settings::set_by_menu(var);
            println!("settings       menu: {var}={to}");
        }
    }
    let budget = |key: &str| value(key).and_then(|v| crate::parse_budget_mb(&v).ok());
    (
        stream.or_else(|| budget("stream_budget")),
        card.or_else(|| budget("card_budget")),
    )
}
fn fg_backend_from_menu(value: &str) -> Option<&'static str> {
    match value {
        "ngx" => Some("ngx"),
        "streamline" | "sl" => Some("streamline"),
        _ => None,
    }
}

fn sr_backend_from_menu(value: &str) -> Option<&'static str> {
    match value {
        "ngx" => Some("ngx"),
        "streamline" | "sl" => Some("streamline"),
        _ => None,
    }
}

fn dlss_preset_from_menu(value: &str) -> Option<&'static str> {
    const NUM: [&str; 15] = [
        "1", "2", "3", "4", "5", "6", "7", "8", "9", "10", "11", "12", "13", "14", "15",
    ];
    match value.trim() {
        "" | "default" | "auto" => None,
        "A" | "a" => Some("A"),
        "B" | "b" => Some("B"),
        "C" | "c" => Some("C"),
        "D" | "d" => Some("D"),
        "E" | "e" => Some("E"),
        "F" | "f" => Some("F"),
        "G" | "g" => Some("G"),
        "H" | "h" => Some("H"),
        "I" | "i" => Some("I"),
        "J" | "j" => Some("J"),
        "K" | "k" => Some("K"),
        "L" | "l" => Some("L"),
        "M" | "m" => Some("M"),
        "N" | "n" => Some("N"),
        "O" | "o" => Some("O"),
        other => other
            .parse::<usize>()
            .ok()
            .and_then(|n| NUM.get(n.checked_sub(1)?).copied()),
    }
}

fn dlss_rr_preset_from_menu(value: &str) -> Option<&'static str> {
    match value.trim() {
        "" | "default" | "auto" | "0" => None,
        "d" | "D" | "4" => Some("d"),
        "e" | "E" | "5" => Some("e"),
        "f" | "F" | "6" => Some("f"),
        _ => None,
    }
}

fn fg_preset_from_menu(value: &str) -> Option<&'static str> {
    match value.trim() {
        "" | "default" | "auto" => None,
        "A" | "a" => Some("A"),
        "B" | "b" => Some("B"),
        "C" | "c" => Some("C"),
        _ => None,
    }
}

#[cfg(test)]
mod fg_backend_tests {
    use super::{
        dlss_preset_from_menu, dlss_rr_preset_from_menu, fg_backend_from_menu, fg_preset_from_menu,
        sr_backend_from_menu,
    };

    #[test]
    fn explicit_ngx_blocks_mfg_auto_selection_while_auto_leaves_it_available() {
        assert_eq!(fg_backend_from_menu("ngx"), Some("ngx"));
        assert_eq!(fg_backend_from_menu("streamline"), Some("streamline"));
        assert_eq!(fg_backend_from_menu("sl"), Some("streamline"));
        assert_eq!(fg_backend_from_menu("auto"), None);
        assert_eq!(fg_backend_from_menu(""), None);
        assert_eq!(fg_backend_from_menu("unknown"), None);
    }

    #[test]
    fn sr_backend_defaults_and_aliases() {
        assert_eq!(sr_backend_from_menu("ngx"), Some("ngx"));
        assert_eq!(sr_backend_from_menu("streamline"), Some("streamline"));
        assert_eq!(sr_backend_from_menu("sl"), Some("streamline"));
        assert_eq!(sr_backend_from_menu("auto"), None);
    }

    #[test]
    fn dlss_and_fg_presets_skip_default() {
        assert_eq!(dlss_preset_from_menu("default"), None);
        assert_eq!(dlss_preset_from_menu("M"), Some("M"));
        assert_eq!(dlss_preset_from_menu("j"), Some("J"));
        assert_eq!(dlss_preset_from_menu("13"), Some("13"));
        assert_eq!(dlss_preset_from_menu("1"), Some("1"));
        assert_eq!(dlss_preset_from_menu("15"), Some("15"));
        assert_eq!(dlss_preset_from_menu("0"), None);
        assert_eq!(dlss_preset_from_menu("16"), None);
        assert_eq!(fg_preset_from_menu("auto"), None);
        assert_eq!(fg_preset_from_menu("B"), Some("B"));
        assert_eq!(dlss_rr_preset_from_menu("default"), None);
        assert_eq!(dlss_rr_preset_from_menu("d"), Some("d"));
        assert_eq!(dlss_rr_preset_from_menu("E"), Some("e"));
        assert_eq!(dlss_rr_preset_from_menu("6"), Some("f"));
        assert_eq!(dlss_rr_preset_from_menu("c"), None);
    }
}

/// `LARP_TITLE_WATCHDOG=0`: the title's watchdog is told to quit. It ends
/// the process when its heartbeat has not changed for 30 one-second ticks,
/// by writing to address 0 (`+0x23cf683`, which reads as a crash); larp
/// feeds the heartbeat while a draw waits for its pipeline, but a stall
/// elsewhere (stream-in, a long driver call) still trips it. In
/// VIctory-NVIDIA every run on an RTX 5060 Laptop that ended at
/// `+0x23cf683` had stood 30 s with its frames stopped first. The flag is
/// set again every half second, as the title may clear it while it starts.
/// Off by default: with it a real hang stays a hang instead of ending.
struct QuietTitleWatchdog {
    stop: std::sync::Arc<std::sync::atomic::AtomicBool>,
    worker: Option<std::thread::JoinHandle<()>>,
}

impl Drop for QuietTitleWatchdog {
    fn drop(&mut self) {
        self.stop.store(true, std::sync::atomic::Ordering::Release);
        if let Some(worker) = self.worker.take() {
            // Wake the worker immediately; joining guarantees it can no longer
            // touch the mapped image when run returns and drops it.
            worker.thread().unpark();
            let _ = worker.join();
        }
    }
}

fn quiet_title_watchdog(base: usize, hash: &blake3::Hash) -> Option<QuietTitleWatchdog> {
    if !std::env::var("LARP_TITLE_WATCHDOG").is_ok_and(|v| v.trim() == "0") {
        return None;
    }
    let Some(flag) = larp_loader::watchdog_quit_flag(base, hash) else {
        eprintln!(
            "LARP_TITLE_WATCHDOG=0: the title's watchdog is not where it is in 1.0.2.1; left alone"
        );
        return None;
    };
    eprintln!("LARP_TITLE_WATCHDOG=0: the title's 30 s watchdog is told to quit");
    let stop = std::sync::Arc::new(std::sync::atomic::AtomicBool::new(false));
    let worker_stop = std::sync::Arc::clone(&stop);
    let worker = std::thread::Builder::new()
        .name("larp-watchdog-off".to_owned())
        .spawn(move || {
            // SAFETY: the guard joins this worker before the mapped image is
            // dropped, so this writable byte remains valid for the worker's life.
            let byte = unsafe { &*(flag as *const std::sync::atomic::AtomicU8) };
            while !worker_stop.load(std::sync::atomic::Ordering::Acquire) {
                byte.fetch_or(1, std::sync::atomic::Ordering::SeqCst);
                std::thread::park_timeout(std::time::Duration::from_millis(500));
            }
        });
    match worker {
        Ok(worker) => Some(QuietTitleWatchdog {
            stop,
            worker: Some(worker),
        }),
        Err(error) => {
            eprintln!(
                "LARP_TITLE_WATCHDOG=0: the title's watchdog could not be told to quit: {error}"
            );
            None
        }
    }
}

#[cfg(test)]
mod quiet_title_watchdog_tests {
    use super::QuietTitleWatchdog;
    use std::sync::{
        Arc,
        atomic::{AtomicBool, Ordering},
    };

    #[test]
    fn dropping_the_guard_stops_and_joins_its_worker() {
        let stop = Arc::new(AtomicBool::new(false));
        let finished = Arc::new(AtomicBool::new(false));
        let worker_stop = Arc::clone(&stop);
        let worker_finished = Arc::clone(&finished);
        let worker = std::thread::spawn(move || {
            while !worker_stop.load(Ordering::Acquire) {
                std::thread::park();
            }
            worker_finished.store(true, Ordering::Release);
        });

        drop(QuietTitleWatchdog {
            stop,
            worker: Some(worker),
        });
        assert!(finished.load(Ordering::Acquire));
    }
}
