//! Sons courts d'Horizon (sonneries) : un WAV en mémoire joué par `PlaySound`, sur la sortie
//! par défaut, sans bloquer. Un seul son à la fois : le suivant coupe le précédent.

use std::sync::Mutex;
use windows::Win32::Media::Audio::{PlaySoundW, SND_ASYNC, SND_MEMORY, SND_NODEFAULT, SND_PURGE};
use windows::core::PCWSTR;

/// Octets du son en cours : Windows les lit pendant toute la lecture, après le retour de
/// `PlaySoundW`. Rendus seulement une fois le son arrêté.
static PLAYING: Mutex<Option<Box<[u8]>>> = Mutex::new(None);

/// Joue `wav` (fichier WAV complet) en coupant le son en cours. Faux si Windows refuse
/// (aucune sortie, données illisibles).
pub fn play(wav: Vec<u8>) -> bool {
    let mut playing = PLAYING.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
    halt();
    let wav = playing.insert(wav.into_boxed_slice());
    // SAFETY : avec SND_MEMORY, le premier argument pointe sur les octets du WAV, gardés dans
    // `PLAYING` jusqu'à l'arrêt de ce son (`halt` avant de les remplacer ou de les rendre).
    unsafe { PlaySoundW(PCWSTR(wav.as_ptr().cast()), None, SND_MEMORY | SND_ASYNC | SND_NODEFAULT) }.as_bool()
}

/// Coupe le son en cours.
pub fn stop() {
    let mut playing = PLAYING.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
    halt();
    *playing = None;
}

fn halt() {
    // SAFETY : aucun son désigné : arrête celui de ce processus (appel synchrone).
    let _ = unsafe { PlaySoundW(PCWSTR::null(), None, SND_PURGE) };
}
