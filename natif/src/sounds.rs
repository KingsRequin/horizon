//! Sonneries (minuteur, pomodoro, alarmes) : chacune réglée séparément dans `[sounds]` de
//! settings.toml (Réglages d'Horizon › Minuteur et alarmes). Les sons du catalogue
//! (`horizon_core::ringtone`) sont embarqués dans l'exe (`sounds/ringtones/<id>.mp3`), décodés
//! à chaque sonnerie puis joués par `horizon_sys::sound`. Hors du fil de l'interface (décodage).

use anyhow::Context;
use horizon_core::ringtone::{self, Ringtone};
use symphonia::core::audio::SampleBuffer;
use symphonia::core::codecs::DecoderOptions;
use symphonia::core::errors::Error;
use symphonia::core::formats::FormatOptions;
use symphonia::core::io::MediaSourceStream;
use symphonia::core::meta::MetadataOptions;
use symphonia::core::probe::Hint;

/// Ce qui sonne.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Purpose {
    Timer,
    Pomodoro,
    Alarm,
}

macro_rules! files {
    ($($id:literal),* $(,)?) => {
        &[$(($id, include_bytes!(concat!("../sounds/ringtones/", $id, ".mp3")) as &[u8])),*]
    };
}

/// Fichier de chaque son du catalogue (le silence n'en a pas).
const FILES: &[(&str, &[u8])] = files!(
    "tonalite-claire",
    "reveil-numerique",
    "reveil-mixe",
    "sonnerie-01",
    "sonnerie-02",
    "sonnerie-03",
    "sonnerie-04",
    "sonnerie-05",
    "sonnerie-06",
    "sonnerie-07",
    "sonnerie-08",
    "sonnerie-09",
    "sonnerie-10",
    "sonnerie-11",
    "sonnerie-12",
    "sonnerie-13",
    "sonnerie-14",
    "sonnerie-15",
    "sonnerie-16",
    "sonnerie-17",
);

/// Sonnerie réglée pour `purpose`.
pub fn chosen(purpose: Purpose) -> Ringtone {
    let s = crate::state::settings().sounds;
    match purpose {
        Purpose::Timer => s.timer,
        Purpose::Pomodoro => s.pomodoro,
        Purpose::Alarm => s.alarm,
    }
}

/// Fait sonner la sonnerie réglée pour `purpose` ; sa durée (ms), `None` si rien ne sonne.
pub fn ring(purpose: Purpose) -> Option<u64> {
    play(chosen(purpose))
}

/// Joue `r` (sonnerie, essai depuis les réglages) en coupant le son en cours ; sa durée (ms),
/// `None` pour le silence ou si elle n'a pas pu être jouée.
pub fn play(r: Ringtone) -> Option<u64> {
    let Some(mp3) = file(r) else {
        stop();
        return None;
    };
    let (samples, rate, channels) = match decode(mp3) {
        Ok(d) => d,
        Err(e) => {
            log::warn!("sonnerie « {} » illisible : {e:#}", r.label());
            return None;
        }
    };
    let ms = ringtone::duration_ms(samples.len() / usize::from(channels.max(1)), rate);
    if !horizon_sys::sound::play(ringtone::wav(&samples, rate, channels)) {
        log::warn!("sonnerie « {} » : Windows ne l'a pas jouée", r.label());
        return None;
    }
    Some(ms)
}

/// Coupe la sonnerie en cours.
pub fn stop() {
    horizon_sys::sound::stop();
}

fn file(r: Ringtone) -> Option<&'static [u8]> {
    FILES.iter().find(|(id, _)| *id == r.id()).map(|(_, b)| *b)
}

/// MP3 → échantillons 16 bits entrelacés, fréquence, nombre de voies.
fn decode(mp3: &'static [u8]) -> anyhow::Result<(Vec<i16>, u32, u16)> {
    let source = MediaSourceStream::new(Box::new(std::io::Cursor::new(mp3)), Default::default());
    let mut hint = Hint::new();
    hint.with_extension("mp3");
    let mut format = symphonia::default::get_probe()
        .format(&hint, source, &FormatOptions::default(), &MetadataOptions::default())
        .context("format")?
        .format;
    let track = format.default_track().context("aucune piste")?;
    let track_id = track.id;
    let mut decoder = symphonia::default::get_codecs().make(&track.codec_params, &DecoderOptions::default()).context("décodeur")?;
    let (mut out, mut rate, mut channels) = (Vec::new(), 0, 0);
    loop {
        let packet = match format.next_packet() {
            Ok(p) => p,
            Err(Error::IoError(e)) if e.kind() == std::io::ErrorKind::UnexpectedEof => break,
            Err(e) => return Err(e).context("lecture"),
        };
        if packet.track_id() != track_id {
            continue;
        }
        let decoded = match decoder.decode(&packet) {
            Ok(d) => d,
            // Trame abîmée : sautée.
            Err(Error::DecodeError(_)) => continue,
            Err(e) => return Err(e).context("décodage"),
        };
        let spec = *decoded.spec();
        (rate, channels) = (spec.rate, spec.channels.count() as u16);
        let mut buf = SampleBuffer::<i16>::new(decoded.capacity() as u64, spec);
        buf.copy_interleaved_ref(decoded);
        out.extend_from_slice(buf.samples());
    }
    anyhow::ensure!(!out.is_empty() && rate > 0 && channels > 0, "aucun son");
    Ok((out, rate, channels))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_ringtone_has_its_file_and_decodes() {
        for r in Ringtone::all() {
            assert_eq!(file(r).is_some(), !r.is_silent(), "{}", r.id());
        }
        assert_eq!(FILES.len(), Ringtone::all().count() - 1, "fichier sans place au catalogue");
        for (id, mp3) in FILES {
            let (samples, rate, channels) = decode(mp3).unwrap_or_else(|e| panic!("{id} : {e:#}"));
            let ms = ringtone::duration_ms(samples.len() / usize::from(channels), rate);
            assert!((5_000..=30_000).contains(&ms), "{id} : {ms} ms");
            assert!(samples.iter().any(|s| s.unsigned_abs() > 3_000), "{id} : silencieux");
        }
    }
}
