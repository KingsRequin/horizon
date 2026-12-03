//! Sonneries du minuteur, du pomodoro et des alarmes : catalogue des sons embarqués
//! (`natif/sounds/ringtones/<id>.mp3`, provenance dans `LICENCE.md`) et mise en WAV des
//! échantillons décodés, que `horizon-sys::sound` fait jouer. Chacune se joue une fois.

use serde::{Deserialize, Deserializer, Serialize, Serializer};

/// Un son du catalogue : nom gardé dans `settings.toml` (et nom de son fichier), libellé.
#[derive(Debug, PartialEq, Eq, Hash)]
pub struct Tone {
    pub id: &'static str,
    pub label: &'static str,
}

const fn tone(id: &'static str, label: &'static str) -> Tone {
    Tone { id, label }
}

/// Catalogue, dans l'ordre des menus ; le premier est le silence (aucun fichier).
pub const TONES: &[Tone] = &[
    tone("aucune", "Aucune"),
    tone("tonalite-claire", "Tonalité claire"),
    tone("reveil-numerique", "Réveil numérique"),
    tone("reveil-mixe", "Réveil mixé"),
    tone("sonnerie-01", "Sonnerie 1"),
    tone("sonnerie-02", "Sonnerie 2"),
    tone("sonnerie-03", "Sonnerie 3"),
    tone("sonnerie-04", "Sonnerie 4"),
    tone("sonnerie-05", "Sonnerie 5"),
    tone("sonnerie-06", "Sonnerie 6"),
    tone("sonnerie-07", "Sonnerie 7"),
    tone("sonnerie-08", "Sonnerie 8"),
    tone("sonnerie-09", "Sonnerie 9"),
    tone("sonnerie-10", "Sonnerie 10"),
    tone("sonnerie-11", "Sonnerie 11"),
    tone("sonnerie-12", "Sonnerie 12"),
    tone("sonnerie-13", "Sonnerie 13"),
    tone("sonnerie-14", "Sonnerie 14"),
    tone("sonnerie-15", "Sonnerie 15"),
    tone("sonnerie-16", "Sonnerie 16"),
    tone("sonnerie-17", "Sonnerie 17"),
];

/// Sonnerie choisie : un son du catalogue, ou le silence.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Ringtone(&'static Tone);

impl Ringtone {
    /// Silence : l'alerte seule.
    pub const NONE: Ringtone = Ringtone(&TONES[0]);

    /// Tout le catalogue, silence compris.
    pub fn all() -> impl Iterator<Item = Ringtone> {
        TONES.iter().map(Ringtone)
    }

    pub fn parse(id: &str) -> Option<Ringtone> {
        Ringtone::all().find(|r| r.id() == id.trim())
    }

    /// Son du catalogue `id` ; le catalogue le contient (vérifié par les tests).
    pub(crate) fn named(id: &str) -> Ringtone {
        Ringtone::parse(id).unwrap_or(Ringtone::NONE)
    }

    pub fn id(self) -> &'static str {
        self.0.id
    }

    pub fn label(self) -> &'static str {
        self.0.label
    }

    pub fn is_silent(self) -> bool {
        self == Ringtone::NONE
    }
}

/// Sonnerie d'un nom inconnu (fichier modifié à la main).
impl Default for Ringtone {
    fn default() -> Self {
        Ringtone::named("tonalite-claire")
    }
}

impl Serialize for Ringtone {
    fn serialize<S: Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
        s.serialize_str(self.id())
    }
}

/// Nom inconnu : la sonnerie par défaut, sans rendre le fichier illisible.
impl<'de> Deserialize<'de> for Ringtone {
    fn deserialize<D: Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        let id = String::deserialize(d)?;
        Ok(Ringtone::parse(&id).unwrap_or_default())
    }
}

/// Fichier WAV complet (PCM 16 bits) d'échantillons entrelacés.
pub fn wav(samples: &[i16], rate: u32, channels: u16) -> Vec<u8> {
    let data_len = (samples.len() * 2) as u32;
    let block = channels * 2;
    let mut out = Vec::with_capacity(44 + data_len as usize);
    out.extend_from_slice(b"RIFF");
    out.extend_from_slice(&(36 + data_len).to_le_bytes());
    out.extend_from_slice(b"WAVEfmt ");
    out.extend_from_slice(&16u32.to_le_bytes());
    out.extend_from_slice(&1u16.to_le_bytes()); // PCM
    out.extend_from_slice(&channels.to_le_bytes());
    out.extend_from_slice(&rate.to_le_bytes());
    out.extend_from_slice(&(rate * u32::from(block)).to_le_bytes()); // octets par seconde
    out.extend_from_slice(&block.to_le_bytes()); // octets par trame
    out.extend_from_slice(&16u16.to_le_bytes()); // bits
    out.extend_from_slice(b"data");
    out.extend_from_slice(&data_len.to_le_bytes());
    for s in samples {
        out.extend_from_slice(&s.to_le_bytes());
    }
    out
}

/// Durée en millisecondes de `frames` trames à `rate` Hz.
pub fn duration_ms(frames: usize, rate: u32) -> u64 {
    if rate == 0 { 0 } else { frames as u64 * 1000 / u64::from(rate) }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ids_are_unique_and_read_back() {
        for r in Ringtone::all() {
            assert_eq!(Ringtone::parse(r.id()), Some(r));
            assert_eq!(Ringtone::all().filter(|o| o.id() == r.id()).count(), 1, "{}", r.id());
            assert_eq!(Ringtone::all().filter(|o| o.label() == r.label()).count(), 1, "{}", r.label());
        }
        assert_eq!(Ringtone::parse(" reveil-numerique ").map(Ringtone::label), Some("Réveil numérique"));
        assert_eq!(Ringtone::parse("klaxon"), None);
        assert!(Ringtone::NONE.is_silent() && !Ringtone::default().is_silent());
        // Les sonneries par défaut sont bien au catalogue (`named` rendrait le silence).
        let d = crate::settings::SoundSettings::default();
        assert!(!d.timer.is_silent() && !d.pomodoro.is_silent() && !d.alarm.is_silent());
    }

    #[test]
    fn serde_uses_the_id_and_forgives_unknown_names() {
        #[derive(Serialize, Deserialize)]
        struct T {
            r: Ringtone,
        }
        let r = Ringtone::named("sonnerie-03");
        assert_eq!(toml::to_string(&T { r }).unwrap().trim(), r#"r = "sonnerie-03""#);
        assert_eq!(toml::from_str::<T>(r#"r = "sonnerie-03""#).unwrap().r, r);
        assert_eq!(toml::from_str::<T>(r#"r = "klaxon""#).unwrap().r, Ringtone::default());
    }

    #[test]
    fn wav_header() {
        let w = wav(&[0, 1, -1, i16::MAX], 44_100, 2);
        let u32_at = |i: usize| u32::from_le_bytes(w[i..i + 4].try_into().unwrap());
        assert_eq!(&w[0..4], b"RIFF");
        assert_eq!(&w[8..16], b"WAVEfmt ");
        assert_eq!(u32_at(4) as usize, w.len() - 8);
        assert_eq!(u32_at(24), 44_100);
        assert_eq!(u32_at(28), 44_100 * 4);
        assert_eq!(&w[36..40], b"data");
        assert_eq!(u32_at(40), 8);
        assert_eq!(&w[50..52], &i16::MAX.to_le_bytes());
        assert_eq!(duration_ms(44_100 * 3 / 2, 44_100), 1500);
        assert_eq!(duration_ms(10, 0), 0);
    }
}
