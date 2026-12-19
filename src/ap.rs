//! Symulacja APU A320 (Honeywell 131-9A, jak w dawnej wersji): przyciski panelu górnego (MASTER SW, START,
//! APU BLEED, PACK 1/2, ENG MASTER 1, APU FIRE), klapa wlotu, rozrusznik, zapłon, AVAIL, prądnica i pobór
//! powietrza, chłodzenie przed wyłączeniem, temperatura spalin, olej, paliwo, ochrona (nadobroty, przegrzanie,
//! olej, pożar z butlą gaśniczą – na ziemi wyładowaną samoczynnie) i scenariusze załogi w zakładkach.

/// Ile razy szybciej płynie czas symulacji niż w samolocie.
const TIME_K: f32 = 3.0;
/// Moc prądnicy APU A320 (kVA) i otoczenie: temperatura (°C), ciśnienie (bar).
pub const GEN_KVA: f32 = 90.0;
pub const T_AMB: f32 = 15.0;
pub const P_AMB: f32 = 1.013;
/// Jak długo przycisk po wciśnięciu jest podświetlony (s, czas samolotu).
const ACT_HOLD: f32 = 4.5;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ApMode {
    Start,
    Flow,
    Loads,
    Stop,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Fault {
    Fire,
    Overspeed,
    Oil,
    Egt,
}

pub const FAULT_OPTS: &[(&str, f32)] = &[("zwykłe wyłączenie (MASTER SW)", 0.0), ("pożar w przedziale APU", 1.0), ("nadobroty (awaria regulatora)", 2.0), ("utrata ciśnienia oleju", 3.0), ("przegrzanie (EGT)", 4.0)];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Agent {
    Armed,
    Disch,
}

#[derive(Clone, Debug)]
pub struct ApuSim {
    pub master: bool,
    pub start_req: bool,
    pub bleed_sw: bool,
    pub gen_sw: bool,
    pub packs: [bool; 2],
    pub eng_start: f32,
    pub elec_load: f32,
    pub flap: f32,
    pub n: f32,
    pub egt: f32,
    pub oil_p: f32,
    pub ff: f32,
    pub fuel_used: f32,
    pub fuel_on: bool,
    pub starter: bool,
    pub ign: bool,
    pub avail_t: f32,
    pub avail: bool,
    pub cool: f32,
    pub since_bleed: f32,
    pub valve: f32,
    pub fault: Option<Fault>,
    pub auto_shut: Option<&'static str>,
    pub master_fault: bool,
    pub fire: bool,
    pub fire_t: f32,
    pub fire_pb: bool,
    pub agent: Option<Agent>,
    pub agent_t: f32,
    pub t: f32,
    pub hist_n: Vec<f32>,
    pub hist_egt: Vec<f32>,
    hist_acc: f32,
    pub rot: f32,
    /// Scenariusz: czas od początku (s, czas samolotu), wciśnięte przyciski (nazwa, chwila), chwila wyłączenia.
    pub sc_t: f32,
    pub acts: Vec<(&'static str, f32)>,
    pub shut_t: Option<f32>,
    pub crew: &'static str,
    pub key: i32,
}

impl Default for ApuSim {
    fn default() -> Self {
        Self {
            master: false,
            start_req: false,
            bleed_sw: false,
            gen_sw: true,
            packs: [false; 2],
            eng_start: 0.0,
            elec_load: 40.0,
            flap: 0.0,
            n: 0.0,
            egt: T_AMB,
            oil_p: 0.0,
            ff: 0.0,
            fuel_used: 0.0,
            fuel_on: false,
            starter: false,
            ign: false,
            avail_t: 0.0,
            avail: false,
            cool: 0.0,
            since_bleed: 999.0,
            valve: 0.0,
            fault: None,
            auto_shut: None,
            master_fault: false,
            fire: false,
            fire_t: 0.0,
            fire_pb: false,
            agent: None,
            agent_t: 0.0,
            t: 0.0,
            hist_n: Vec::new(),
            hist_egt: Vec::new(),
            hist_acc: 0.0,
            rot: 0.0,
            sc_t: 0.0,
            acts: Vec::new(),
            shut_t: None,
            crew: "",
            key: -1,
        }
    }
}

impl ApuSim {
    /// Stan na początku zakładki: zimne APU albo pracujące (AVAIL), z poborem powietrza albo bez.
    pub fn preset(&mut self, running: bool, bleed: bool, key: i32) {
        *self = ApuSim { key, ..Default::default() };
        if running {
            self.master = true;
            self.flap = 1.0;
            self.n = 100.0;
            self.egt = 420.0;
            self.oil_p = 55.0;
            self.ff = 90.0;
            self.fuel_on = true;
            self.avail_t = 5.0;
            self.avail = true;
            self.bleed_sw = bleed;
            self.valve = if bleed { 1.0 } else { 0.0 };
            self.since_bleed = if bleed { 0.0 } else { 999.0 };
            if bleed {
                self.packs = [true, true];
            }
        }
    }

    pub fn acting(&self, name: &str) -> bool {
        self.acts.iter().any(|(n, t)| *n == name && self.sc_t - t < ACT_HOLD)
    }
    fn pressed(&self, name: &str) -> bool {
        self.acts.iter().any(|(n, _)| *n == name)
    }
    fn due(&self, name: &str, at: Option<f32>) -> bool {
        at.is_some_and(|a| self.sc_t >= a) && !self.pressed(name)
    }
    fn press(&mut self, name: &'static str, crew: &'static str) {
        self.acts.push((name, self.sc_t));
        self.crew = crew;
    }
    fn set_master(&mut self, m: bool) {
        self.master = m;
        if !m {
            self.master_fault = false;
        } else if !self.fire {
            self.auto_shut = None;
        }
    }

    pub fn bleed_demand(&self) -> f32 {
        self.valve * ((if self.packs[0] { 0.32f32 } else { 0.0 }) + (if self.packs[1] { 0.32 } else { 0.0 }) + (if self.eng_start > 0.0 { 0.6 } else { 0.0 })).min(1.0)
    }
    pub fn gen_on(&self) -> bool {
        self.avail && self.gen_sw && !self.fire
    }
    pub fn elec_frac(&self) -> f32 {
        if self.gen_on() { (self.elec_load / GEN_KVA).min(1.0) } else { 0.0 }
    }
    pub fn egt_limit(&self) -> f32 {
        if self.avail { 760.0 } else { 1000.0 }
    }

    fn shut_down(&mut self, why: &'static str) {
        self.fuel_on = false;
        self.starter = false;
        self.ign = false;
        self.start_req = false;
        self.avail = false;
        self.avail_t = 0.0;
        self.cool = 0.0;
        self.auto_shut = Some(why);
        self.master_fault = true;
    }

    /// Co i kiedy wciska załoga (czas samolotu od początku scenariusza).
    fn crew_script(&mut self, mode: ApMode, fault: usize) {
        match mode {
            ApMode::Start => {
                if self.due("MASTER SW", Some(3.0)) {
                    self.press("MASTER SW", "załoga włącza MASTER SW");
                    self.set_master(true);
                }
                if self.due("START", Some(9.0)) {
                    self.press("START", "załoga wciska START");
                    self.start_req = true;
                }
            }
            ApMode::Loads => {
                if self.due("APU BLEED", Some(4.0)) {
                    self.press("APU BLEED", "załoga włącza APU BLEED");
                    self.bleed_sw = true;
                }
                if self.due("PACK 1", Some(14.0)) {
                    self.press("PACK 1", "załoga włącza PACK 1");
                    self.packs[0] = true;
                }
                if self.due("PACK 2", Some(24.0)) {
                    self.press("PACK 2", "załoga włącza PACK 2");
                    self.packs[1] = true;
                }
                if self.due("ENG MASTER 1", Some(45.0)) {
                    self.press("ENG MASTER 1", "załoga uruchamia silnik 1 – powietrze z APU kręci jego rozrusznikiem");
                    self.eng_start = 40.0;
                }
            }
            ApMode::Stop => {
                if fault == 0 {
                    if self.due("MASTER SW", Some(4.0)) {
                        self.press("MASTER SW", "załoga wyłącza MASTER SW");
                        self.set_master(false);
                    }
                    return;
                }
                if self.sc_t >= 3.0 && self.fault.is_none() {
                    self.fault = Some([Fault::Fire, Fault::Overspeed, Fault::Oil, Fault::Egt][fault - 1]);
                    if fault == 1 {
                        self.fire = true;
                    }
                    self.crew = "";
                }
                if self.auto_shut.is_some() && self.shut_t.is_none() {
                    self.shut_t = Some(self.sc_t);
                }
                let t0 = self.shut_t;
                if fault == 1 {
                    if self.due("APU FIRE", t0.map(|t| t + 2.0)) {
                        self.press("APU FIRE", "załoga wciska APU FIRE (odcięcie paliwa i powietrza)");
                        self.fire_pb = true;
                    }
                    if self.due("MASTER SW", t0.map(|t| t + 9.0)) {
                        self.press("MASTER SW", "załoga wyłącza MASTER SW");
                        self.set_master(false);
                    }
                } else if self.due("MASTER SW", t0.map(|t| t + 5.0)) {
                    self.press("MASTER SW", "załoga wyłącza MASTER SW – gaśnie FAULT");
                    self.set_master(false);
                }
            }
            ApMode::Flow => {}
        }
    }

    /// Krok: scenariusz zakładki (gdy `run`) i maszyna APU.
    pub fn step(&mut self, mode: ApMode, fault: usize, load: f32, run: bool, dt_real: f32) {
        let ds = dt_real.min(0.05) * TIME_K;
        self.elec_load = load;
        if run {
            self.sc_t += ds;
            self.crew_script(mode, fault);
        }
        self.t += ds;
        let flap_t = if self.master || self.n > 7.0 { 1.0 } else { 0.0 };
        self.flap += (flap_t - self.flap).clamp(-ds / 20.0, ds / 20.0);
        if self.start_req && self.master && self.flap >= 1.0 && !self.fuel_on && !self.master_fault && !self.fire && self.n < 55.0 {
            self.starter = true;
        }
        if self.starter && (self.n >= 55.0 || !self.master) {
            self.starter = false;
        }
        if self.starter && self.n >= 7.0 && !self.fuel_on {
            self.fuel_on = true;
        }
        self.ign = self.fuel_on && self.n < 55.0 && !self.avail;
        if !self.master && self.fuel_on {
            if self.avail && self.since_bleed < 60.0 && self.cool <= 0.0 && self.n > 90.0 && self.auto_shut.is_none() {
                self.cool = 60.0;
            }
            if self.cool > 0.0 {
                self.cool -= ds;
                if self.cool <= 0.0 {
                    self.fuel_on = false;
                }
            } else {
                self.fuel_on = false;
            }
        }
        if !self.master {
            self.start_req = false;
            self.avail = false;
            self.avail_t = 0.0;
        }
        let over = self.fault == Some(Fault::Overspeed);
        let dn = if self.fuel_on {
            let target = if over && self.avail { 112.0 } else { 100.0 };
            if self.n < 95.0 && !self.avail { 1.25 + 0.012 * self.n + if self.starter { 0.5 } else { 0.0 } } else { (target - self.n) / if over { 4.0 } else { 1.6 } }
        } else if self.starter {
            2.4
        } else {
            -(self.n / 11.0 + if self.n > 0.1 { 0.3 } else { 0.0 })
        };
        self.n = (self.n + dn * ds).max(0.0);
        if self.fuel_on && self.master && self.n > 95.0 {
            self.avail_t += ds;
        } else if !self.fuel_on {
            self.avail_t = 0.0;
        }
        if !self.avail && self.avail_t > 2.0 && self.master {
            self.avail = true;
            self.start_req = false;
        }
        let v_t = if self.bleed_sw && self.avail && self.cool <= 0.0 && !self.fire { 1.0 } else { 0.0 };
        self.valve += (v_t - self.valve).clamp(-ds / 2.0, ds / 2.0);
        self.since_bleed = if self.valve > 0.05 && self.bleed_demand() > 0.01 { 0.0 } else { self.since_bleed + ds };
        if self.eng_start > 0.0 {
            self.eng_start = (self.eng_start - ds).max(0.0);
        }
        let bd = self.bleed_demand();
        let mut egt_t = T_AMB;
        if self.fuel_on {
            egt_t = if !self.avail {
                let k = ((self.n - 7.0) / 80.0).clamp(0.0, 1.0);
                100.0 + 560.0 * (std::f32::consts::PI * (k * 1.1).min(1.0)).sin().max(0.0).powf(0.8) + 300.0 * k
            } else {
                380.0 + 110.0 * self.elec_frac() + 190.0 * bd
            };
            if self.fault == Some(Fault::Egt) && self.avail {
                egt_t += 520.0;
            }
        }
        let tau = if self.fuel_on { 1.6 } else { 22.0 };
        self.egt += (egt_t - self.egt) * (ds / tau).min(1.0);
        let oil = self.fault == Some(Fault::Oil);
        let oil_t = if oil { 4.0 } else { 55.0 * (self.n / 100.0).powf(1.4) };
        self.oil_p += (oil_t - self.oil_p) * (ds / if oil { 3.0 } else { 1.0 }).min(1.0);
        // 131-9A: ok. 80 kg/h bez obciążenia, do ok. 160 kg/h przy pełnym prądzie i poborze powietrza
        self.ff = if self.fuel_on { if self.avail { 80.0 + 30.0 * self.elec_frac() + 55.0 * bd } else { 35.0 + 0.5 * self.n } } else { 0.0 };
        self.fuel_used += self.ff * ds / 3600.0;
        if self.fuel_on && self.auto_shut.is_none() {
            if self.n > 107.0 {
                self.shut_down("NADOBROTY POWYŻEJ 107%");
            } else if self.egt > self.egt_limit() + 15.0 {
                self.shut_down("PRZEGRZANIE – EGT PONAD GRANICĘ");
            } else if self.avail && self.oil_p < 20.0 {
                self.shut_down("NISKIE CIŚNIENIE OLEJU");
            }
        }
        if self.fire {
            self.fire_t += ds;
            if self.fuel_on {
                self.shut_down("POŻAR APU");
            }
            if self.agent.is_none() {
                self.agent = Some(Agent::Armed);
            }
            if self.agent == Some(Agent::Armed) && self.fire_t > 3.0 {
                self.agent = Some(Agent::Disch);
            }
        }
        if self.agent == Some(Agent::Disch) {
            self.agent_t += ds;
            if self.agent_t > 2.5 {
                self.fire = false;
            }
        }
        self.hist_acc += ds;
        if self.hist_acc > 0.5 {
            self.hist_acc = 0.0;
            self.hist_n.push(self.n);
            self.hist_egt.push(self.egt);
            if self.hist_n.len() > 120 {
                self.hist_n.remove(0);
                self.hist_egt.remove(0);
            }
        }
        // obrót wirnika na modelu – pokazowo
        self.rot = (self.rot + self.n / 100.0 * 26.0 * dt_real.min(0.05)) % std::f32::consts::TAU;
    }

    /// Scenariusz skończony (do „Jeszcze raz” w górnym pasku).
    pub fn done(&self, mode: ApMode) -> bool {
        match mode {
            ApMode::Start => self.avail && self.sc_t > 60.0,
            ApMode::Loads => self.sc_t > 95.0,
            ApMode::Stop => self.sc_t > 12.0 && self.n < 1.0 && !self.fire,
            ApMode::Flow => false,
        }
    }

    pub fn phase(&self) -> String {
        if self.fire {
            return if self.agent == Some(Agent::Disch) { "pożar – butla gaśnicza wyładowana".into() } else { "POŻAR APU – samoczynne wyłączenie".into() };
        }
        if let Some(w) = self.auto_shut {
            if self.n > 1.0 {
                return format!("samoczynne wyłączenie: {}", w.to_lowercase().replace("apu", "APU").replace("egt", "EGT"));
            }
        }
        if self.cool > 0.0 {
            return format!("chłodzenie przed wyłączeniem – jeszcze {} s", self.cool.ceil() as i32);
        }
        if self.master_fault {
            return format!("wyłączone przez sterownik ({}) – trzeba wyłączyć MASTER SW", self.auto_shut.unwrap_or("usterka").to_lowercase().replace("apu", "APU").replace("egt", "EGT"));
        }
        if self.starter && !self.fuel_on {
            return "rozrusznik kręci wirnikiem (przed zapłonem)".into();
        }
        if !self.fuel_on && self.n > 1.0 {
            return "wybieg – wirnik zwalnia".into();
        }
        if self.avail {
            return "APU pracuje (AVAIL)".into();
        }
        if self.fuel_on {
            return if self.n < 55.0 { "zapłon – rozrusznik i spalanie razem".into() } else { "turbina sama przyspiesza do 100%".into() };
        }
        if self.master && self.flap < 1.0 {
            return "otwiera się klapa wlotu".into();
        }
        if self.master {
            return if self.start_req { "czekanie na klapę".into() } else { "gotowe do rozruchu – START".into() };
        }
        if let Some(w) = self.auto_shut {
            return format!("wyłączone: {}", w.to_lowercase().replace("apu", "APU").replace("egt", "EGT"));
        }
        if self.flap > 0.01 { "zamyka się klapa wlotu".into() } else { "APU wyłączone".into() }
    }

    /// Stacje przepływu: (nazwa, ciśnienie bar, temperatura °C).
    pub fn stations(&self) -> [(&'static str, f32, f32); 5] {
        let k = (self.n / 100.0).powi(2);
        let p3 = P_AMB * (1.0 + 3.0 * k);
        let t3 = T_AMB + 175.0 * k;
        let hot = if self.fuel_on { self.egt + 330.0 * k } else { self.egt };
        let pb = P_AMB + 2.6 * k * self.valve.max(0.3);
        [("wlot", P_AMB, T_AMB), ("za sprężarką", p3, t3), ("przed turbiną", p3 * 0.95, hot), ("wylot", P_AMB, self.egt), ("powietrze dla samolotu", pb, T_AMB + 190.0 * k)]
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn run(mode: ApMode, fault: usize, secs: f32, s: &mut ApuSim) {
        let mut t = 0.0;
        while t < secs {
            s.step(mode, fault, 40.0, true, 0.02);
            t += 0.02;
        }
    }

    #[test]
    fn start_reaches_avail() {
        let mut s = ApuSim::default();
        run(ApMode::Start, 0, 40.0, &mut s);
        assert!(s.avail, "N {} faza {}", s.n, s.phase());
        assert!(s.egt < 760.0);
    }

    #[test]
    fn fire_shuts_down_and_extinguishes() {
        let mut s = ApuSim::default();
        s.preset(true, true, 1);
        run(ApMode::Stop, 1, 30.0, &mut s);
        assert!(!s.fire && s.agent == Some(Agent::Disch) && !s.fuel_on);
    }

    #[test]
    fn overspeed_trips() {
        let mut s = ApuSim::default();
        s.preset(true, false, 2);
        run(ApMode::Stop, 2, 20.0, &mut s);
        assert_eq!(s.auto_shut, Some("NADOBROTY POWYŻEJ 107%"));
    }
}
