#[cfg(target_os = "linux")]
mod native {
    pub struct Gpu;
    impl Gpu {
        pub fn new()->Self{Self}
        pub fn usage(&self)->Option<f64> {
            std::fs::read_dir("/sys/class/drm").ok()?.flatten()
                .filter_map(|entry|std::fs::read_to_string(entry.path().join("device/gpu_busy_percent")).ok())
                .filter_map(|s|s.trim().parse::<f64>().ok())
                .filter(|v|(0.0..=100.0).contains(v)).reduce(f64::max)
        }
    }
}
#[cfg(windows)]
mod native {
    use std::{collections::HashMap,ptr::{null,null_mut}};
    use windows_sys::Win32::System::Performance::*;

    pub struct Gpu { query:PDH_HQUERY, counter:PDH_HCOUNTER }
    impl Drop for Gpu {
        fn drop(&mut self){if !self.query.is_null(){unsafe {PdhCloseQuery(self.query);}}}
    }
    impl Gpu {
        pub fn new()->Self {
            let path:Vec<_>=r"\GPU Engine(*)\Utilization Percentage".encode_utf16().chain([0]).collect();
            let mut s=Self{query:null_mut(),counter:null_mut()};
            unsafe {
                if PdhOpenQueryW(null(),0,&mut s.query)==0 &&
                    PdhAddEnglishCounterW(s.query,path.as_ptr(),0,&mut s.counter)==0 {
                    PdhCollectQueryData(s.query);
                } else {s.counter=null_mut();}
            }
            s
        }
        pub fn usage(&self)->Option<f64>{
            // PDH returns an array followed by NUL-terminated instance names in this buffer.
            unsafe {
                if self.counter.is_null() || PdhCollectQueryData(self.query)!=0 {return None;}
                let (mut bytes,mut count)=(0,0);
                if PdhGetFormattedCounterArrayW(self.counter,PDH_FMT_DOUBLE,&mut bytes,&mut count,null_mut())!=PDH_MORE_DATA || bytes>16_777_216{return None;}
                let mut buf=vec![0u64;(bytes as usize).div_ceil(8)];
                let ptr=buf.as_mut_ptr().cast::<PDH_FMT_COUNTERVALUE_ITEM_W>();
                if PdhGetFormattedCounterArrayW(self.counter,PDH_FMT_DOUBLE,&mut bytes,&mut count,ptr)!=0 ||
                    count as usize>buf.len()*8/std::mem::size_of::<PDH_FMT_COUNTERVALUE_ITEM_W>(){return None;}
                let mut engines=HashMap::<String,f64>::new();
                for item in std::slice::from_raw_parts(ptr,count as usize) {
                    if item.FmtValue.CStatus>1 {continue;}
                    let start=item.szName as usize;
                    let end=buf.as_ptr() as usize+buf.len()*8;
                    if start<buf.as_ptr() as usize || start>=end || start%2!=0{continue;}
                    let name=std::slice::from_raw_parts(item.szName,((end-start)/2).min(512));
                    let name=String::from_utf16_lossy(&name[..name.iter().position(|v|*v==0)?]);
                    if let Some((_,engine))=name.split_once("_luid_") {
                        let value=item.FmtValue.Anonymous.doubleValue;
                        if value.is_finite() && value>=0.0 {*engines.entry(engine.to_owned()).or_default()+=value;}
                    }
                }
                engines.into_values().reduce(f64::max).map(|v|v.min(100.0))
            }
        }
    }
}
pub use native::Gpu;
#[cfg(test)]
mod tests {
    #[test] fn bounded_if_available(){
        let gpu=super::Gpu::new();
        std::thread::sleep(std::time::Duration::from_millis(300));
        let sample=gpu.usage();
        println!("GPU counter available: {}",sample.is_some());
        if let Some(value)=sample {assert!((0.0..=100.0).contains(&value));}
    }
}
