//! Local, generic desktop notices. No user-supplied strings cross the IPC boundary.
use std::{sync::Mutex,time::{Duration,Instant}};

static LAST: Mutex<Option<Instant>> = Mutex::new(None);

fn message(english: bool, test: bool) -> &'static str {
    match (english,test) {
        (true,true) => "Test notification from AEGIS.",
        (true,false) => "New activity. Open Events in AEGIS to review.",
        (false,true) => "Powiadomienie testowe AEGIS.",
        (false,false) => "Nowa aktywność. Sprawdź Zdarzenia w AEGIS.",
    }
}

fn reserve(last: &mut Option<Instant>, now: Instant) -> Result<(),String> {
    if last.is_some_and(|then|now.saturating_duration_since(then)<Duration::from_secs(12)) {
        return Err("cooldown".into());
    }
    *last=Some(now);
    Ok(())
}

pub fn send(owner: isize, english: bool, test: bool) -> Result<(),String> {
    {
        let mut last=LAST.lock().map_err(|_|"notification-lock")?;
        reserve(&mut last, Instant::now())?;
    }
    platform::send(owner,message(english,test))
}

#[cfg(target_os="linux")]
mod platform {
    use gio::{BusType,Cancellable,DBusCallFlags,glib::{Variant,variant::ToVariant}};
    use std::collections::HashMap;

    fn payload(text: &str) -> Variant {
        let actions: Vec<String> = vec![];
        let hints: HashMap<String,Variant> = HashMap::new();
        ("AEGIS",0u32,"dialog-information","AEGIS",text,actions,hints,-1i32).to_variant()
    }

    pub fn send(_:isize,text:&str) -> Result<(),String> {
        let bus = gio::bus_get_sync(BusType::Session,None::<&Cancellable>)
            .map_err(|_|"session-bus")?;
        let reply = bus.call_sync(Some("org.freedesktop.Notifications"),
            "/org/freedesktop/Notifications","org.freedesktop.Notifications","Notify",
            Some(&payload(text)),None,DBusCallFlags::NONE,3000,None::<&Cancellable>)
            .map_err(|_|"notification-service")?;
        match reply.get::<(u32,)>() {
            Some((id,)) if id>0 => Ok(()),
            _ => Err("notification-reply".into())
        }
    }

    #[test]
    fn typed_dbus_request() {
        let data=payload("test");
        assert_eq!(data.type_().as_str(),"(susssasa{sv}i)");
        assert_eq!(data.child_value(4).str(),Some("test"));
    }
}

#[cfg(windows)]
mod platform {
    use windows_sys::Win32::UI::{
        Shell::{Shell_NotifyIconW,NOTIFYICONDATAW,NIF_INFO,NIF_ICON,NIF_TIP,NIIF_INFO,
            NIIF_RESPECT_QUIET_TIME,NIM_ADD,NIM_MODIFY,NIM_DELETE},
        WindowsAndMessaging::{LoadIconW,IDI_INFORMATION,IsWindow}
    };
    use std::time::Duration;

    fn fill(dst:&mut [u16],src:&str){
        let max=dst.len().saturating_sub(1);
        for (out,ch) in dst.iter_mut().take(max).zip(src.encode_utf16()){*out=ch;}
    }

    fn icon(owner:isize)->NOTIFYICONDATAW {
        // A separate short-lived status icon is owned by our own webview window.
        let mut data:NOTIFYICONDATAW=unsafe{std::mem::zeroed()};
        data.cbSize=std::mem::size_of::<NOTIFYICONDATAW>() as u32;
        data.hWnd=owner as _;
        data.uID=0x4145;
        data
    }

    pub fn send(owner:isize,text:&str) -> Result<(),String>{
        let mut data=icon(owner);
        if unsafe{IsWindow(data.hWnd)}==0{return Err("owner-window".into());}
        data.uFlags=NIF_ICON|NIF_TIP;
        // The system owns this shared icon.
        data.hIcon=unsafe{LoadIconW(std::ptr::null_mut(),IDI_INFORMATION)};
        fill(&mut data.szTip,"AEGIS");
        if data.hIcon.is_null() || unsafe{Shell_NotifyIconW(NIM_ADD,&data)}==0{
            return Err("notification-area".into());
        }
        data.uFlags=NIF_INFO;
        data.dwInfoFlags=NIIF_INFO|NIIF_RESPECT_QUIET_TIME;
        fill(&mut data.szInfoTitle,"AEGIS");
        fill(&mut data.szInfo,text);
        let sent=unsafe{Shell_NotifyIconW(NIM_MODIFY,&data)}!=0;
        if sent {
            std::thread::spawn(move||{
                std::thread::sleep(Duration::from_secs(10));
                unsafe { Shell_NotifyIconW(NIM_DELETE,&icon(owner)); }
            });
            Ok(())
        } else {
            unsafe { Shell_NotifyIconW(NIM_DELETE,&data); }
            Err("notification-service".into())
        }
    }

    #[test]
    fn windows_text_is_terminated() {
        let mut d=icon(0);
        fill(&mut d.szInfo,super::message(false,false));
        let end=d.szInfo.iter().position(|v|*v==0).unwrap();
        assert_eq!(String::from_utf16(&d.szInfo[..end]).unwrap(),super::message(false,false));
        let mut short=[0u16;3];
        fill(&mut short,"AEGIS");
        assert_eq!(short,[65,69,0]);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn repeated_requests_are_bounded(){
        let mut last=None;
        let t=Instant::now();
        assert!(reserve(&mut last,t).is_ok());
        assert!(reserve(&mut last,t+Duration::from_secs(11)).is_err());
        assert!(reserve(&mut last,t+Duration::from_secs(12)).is_ok());
        for en in [true,false] { for test in [true,false] {
            let s=message(en,test);
            assert!(s.contains("AEGIS") && s.encode_utf16().count()<255);
        }}
    }
}
