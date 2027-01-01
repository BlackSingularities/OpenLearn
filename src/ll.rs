//! Laboratorium świateł zewnętrznych A320 (jak w dawnej wersji): lądowanie nocą (wysokość, prędkość, przebyta
//! droga, które światła świecą), lampy PAPI, zjazd z pasa i rytm błysków beaconu i stroboskopów. Rysunki –
//! `ui::lights_ui`.

/// Długość pętli lądowania nocą (s).
pub const LAND_CYCLE: f32 = 19.0;
/// Ścieżka 3° (zniżanie ok. 3,5 m/s) od 30 m do wyrównania na 12 m, wyrównanie i przyziemienie (s od początku pętli).
const VS: f32 = 3.5;
const H_FLARE: f32 = 12.0;
const T_FLARE: f32 = (30.0 - H_FLARE) / VS;
const T_TD: f32 = T_FLARE + 5.0;
const V_APP: f32 = 68.0;
const V_TAXI: f32 = 11.0;

#[derive(Clone, Copy, Debug, Default)]
pub struct Approach {
    /// Wysokość kół nad pasem (m), pochylenie (°), prędkość (m/s), droga od początku pętli (m).
    pub h: f32,
    pub pitch: f32,
    pub v: f32,
    pub d: f32,
    pub landing: bool,
    pub taxi: bool,
}

fn h_at(t: f32) -> f32 {
    if t >= T_TD {
        return 0.0;
    }
    if t < T_FLARE {
        return 30.0 - VS * t;
    }
    // wyrównanie: zniżanie łagodnieje aż do przyziemienia (na początku tak samo szybkie jak na ścieżce)
    let u = (t - T_FLARE) / (T_TD - T_FLARE);
    H_FLARE * (1.0 - u).powf(VS * (T_TD - T_FLARE) / H_FLARE)
}

fn v_at(t: f32) -> f32 {
    if t < T_TD {
        V_APP - 4.0 * t / T_TD
    } else {
        (V_APP - 4.0 - (t - T_TD) * 9.0).max(V_TAXI)
    }
}

pub fn approach(t: f32) -> Approach {
    let t = t.clamp(0.0, LAND_CYCLE);
    // droga – całka prędkości (krok 0,05 s)
    let n = (t / 0.05) as usize;
    let mut d = 0.0;
    for i in 0..n {
        d += v_at(i as f32 * 0.05) * 0.05;
    }
    d += v_at(t) * (t - n as f32 * 0.05);
    let h = h_at(t);
    let v = v_at(t);
    let pitch = if h > H_FLARE {
        3.0
    } else if h > 0.0 {
        3.0 + 2.5 * (1.0 - h / H_FLARE)
    } else {
        (5.5 * (1.0 - (t - T_TD - 0.8) / 1.5)).clamp(0.0, 5.5)
    };
    Approach { h, pitch, v, d, landing: v > 16.0, taxi: v <= 16.0 || h < 30.0 }
}

/// Droga przebyta do chwili, gdy samolot jest 15 m nad pasem (nad progiem pasa).
pub fn d_threshold() -> f32 {
    let mut t = 0.0;
    while h_at(t) > 15.0 && t < T_TD {
        t += 0.01;
    }
    approach(t).d
}

/// Kolory lamp PAPI (od strony pasa): `true` – biała. Kąt patrzenia na lampy w stopniach.
pub fn papi(angle: f32) -> [bool; 4] {
    let thr = [3.5f32, 3.17, 2.83, 2.5];
    [angle > thr[0], angle > thr[1], angle > thr[2], angle > thr[3]]
}

/// Błysk w chwili `t`: okres, czas świecenia, przesunięcie (jak w modelu samolotu).
pub fn blink(t: f32, period: f32, width: f32, phase: f32) -> bool {
    (t + phase).rem_euclid(period) < width
}
pub fn beacon_on(t: f32) -> bool {
    blink(t, BEACON_T, 0.16, 0.0)
}
/// Okres beaconu: ok. 55 błysków na minutę.
pub const BEACON_T: f32 = 1.09;
/// Stroboskopy na końcach skrzydeł: dwa błyski jeden po drugim co 1,2 s.
pub fn strobe_on(t: f32) -> bool {
    blink(t, 1.2, 0.06, 0.3) || blink(t, 1.2, 0.06, 0.15)
}
/// Stroboskop na ogonie: jeden błysk, razem z pierwszym błyskiem skrzydeł.
pub fn strobe_tail_on(t: f32) -> bool {
    blink(t, 1.2, 0.06, 0.3)
}

/// Zjazd z pasa: start na pasie (m drogi `flight::ROLLOUT`), prędkość (m/s), postój na końcu pętli (s).
pub const EXIT_D0: f32 = 2860.0;
pub const EXIT_V: f32 = 10.0;
pub const EXIT_HOLD: f32 = 2.5;
/// Reflektory zjazdu gasną, gdy samolot zjedzie z pasa (v układu pasa poniżej tej wartości).
pub const EXIT_OFF_V: f32 = -95.0;

/// Reflektor skrzydła i światła logo: na początku zgaszone, po chwili pilot je włącza.
pub const LIGHT_ON_T: f32 = 3.5;
pub fn light_on(t: f32) -> bool {
    t > LIGHT_ON_T
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn approach_lands_and_slows() {
        assert!(approach(0.0).h > 25.0);
        let a = approach(T_TD + 0.1);
        assert_eq!(a.h, 0.0);
        assert!(approach(LAND_CYCLE).v <= V_TAXI + 0.1);
        assert!(approach(LAND_CYCLE).taxi && !approach(LAND_CYCLE).landing);
        // przyziemienie kilkaset metrów za progiem
        let td = approach(T_TD).d - d_threshold();
        assert!(td > 150.0 && td < 500.0, "przyziemienie {td} m za progiem");
    }

    #[test]
    fn papi_on_slope() {
        assert_eq!(papi(3.0), [false, false, true, true]);
        assert_eq!(papi(4.0), [true; 4]);
    }
}
