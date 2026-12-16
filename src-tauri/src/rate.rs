use std::{collections::HashMap,time::Instant};

#[derive(Default)]
pub struct Meter {
    last: Option<Instant>,
    counters: HashMap<String,(u64,u64)>,
}

pub type Rates = (f64,f64);
impl Meter {
    pub fn tick(&mut self, now:Instant, totals:HashMap<String,(u64,u64)>)->HashMap<String,Rates> {
        let elapsed=self.last.replace(now).map(|t|now.saturating_duration_since(t).as_secs_f64());
        let previous=std::mem::replace(&mut self.counters,totals);
        let Some(seconds)=elapsed.filter(|s|*s>=0.2 && *s<=30.0) else{return HashMap::new()};
        self.counters.iter().filter_map(|(name,(rx,tx))|{
            let (a,b)=previous.get(name)?;
            Some((name.clone(),(rx.checked_sub(*a)? as f64/seconds,tx.checked_sub(*b)? as f64/seconds)))
        }).collect()
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    use std::time::Duration;
    #[test] fn elapsed_and_counter_reset() {
        let mut m=Meter::default();
        let now=Instant::now();
        let tick=|s|now+Duration::from_secs(s);
        let sample=|n|HashMap::from([("eth".into(),(n,2*n))]);
        assert!(m.tick(now,sample(50)).is_empty());
        assert_eq!(m.tick(tick(2),sample(80))["eth"],(15.0,30.0));
        assert!(m.tick(tick(3),sample(5)).is_empty());
        assert!(m.tick(tick(40),sample(15)).is_empty());
        assert!(m.tick(tick(41),HashMap::new()).is_empty());
        assert!(m.tick(tick(42),sample(40)).is_empty());
        assert_eq!(m.tick(tick(43),sample(40))["eth"],(0.0,0.0));
    }
}
