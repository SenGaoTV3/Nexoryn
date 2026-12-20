use super::{Manager, Media, Session, Track};
use std::{
    sync::atomic::{AtomicUsize, Ordering},
    time::Instant,
};
use tauri::{AppHandle, Emitter};
use windows::Foundation::TypedEventHandler;

static REV: AtomicUsize = AtomicUsize::new(0);
pub(super) fn invalidate(app: &AppHandle) {
    REV.fetch_add(1, Ordering::Relaxed);
    let _ = app.emit("media-dirty", ());
}
#[derive(Default)]
pub(super) struct Cache {
    last: Option<(usize, Instant, Option<Track>)>,
    manager: Option<(Manager, i64)>,
    observed: Option<(Session, [Option<i64>; 3])>,
}
impl Cache {
    fn detach(&mut self) {
        if let Some((s, [a, b, c])) = self.observed.take() {
            if let Some(id) = a {
                let _ = s.RemovePlaybackInfoChanged(id);
            }
            if let Some(id) = b {
                let _ = s.RemoveMediaPropertiesChanged(id);
            }
            if let Some(id) = c {
                let _ = s.RemoveTimelinePropertiesChanged(id);
            }
        }
    }
    pub(super) fn get(
        &mut self,
        service: &Media,
        app: &AppHandle,
        known: String,
    ) -> Result<Option<Track>, String> {
        let rev = REV.load(Ordering::Relaxed);
        if !self
            .last
            .as_ref()
            .is_some_and(|(r, t, _)| *r == rev && t.elapsed().as_millis() < 900)
        {
            let session = service.session()?;
            macro_rules! event {
                () => {{
                    let a = app.clone();
                    TypedEventHandler::new(move |_, _| {
                        invalidate(&a);
                        Ok(())
                    })
                }};
            }
            let mgr = service.0.lock().map_err(|_| "SMTC bận")?.clone();
            if self.manager.as_ref().map(|m| &m.0) != mgr.as_ref() {
                if let Some((m, id)) = self.manager.take() {
                    let _ = m.RemoveCurrentSessionChanged(id);
                }
                if let Some(m) = mgr {
                    if let Ok(id) = m.CurrentSessionChanged(&event!()) {
                        self.manager = Some((m, id))
                    }
                }
            }
            if self.observed.as_ref().map(|s| &s.0) != session.as_ref() {
                self.detach();
                if let Some(s) = &session {
                    self.observed = Some((
                        s.clone(),
                        [
                            s.PlaybackInfoChanged(&event!()).ok(),
                            s.MediaPropertiesChanged(&event!()).ok(),
                            s.TimelinePropertiesChanged(&event!()).ok(),
                        ],
                    ));
                }
            }
            let old = self.last.as_ref().and_then(|v| v.2.as_ref());
            let mut next = session
                .as_ref()
                .map(|s| super::read(s, old.map_or("", |v| v.id.as_str())))
                .transpose()
                .map_err(|_| "Phiên phát đang thay đổi")?;
            if let (Some(t), Some(prev)) = (&mut next, old) {
                if t.id == prev.id {
                    t.cover = self.last.as_mut().and_then(|v| v.2.as_mut()?.cover.take());
                }
            }
            crate::modules::system_monitor::runtime::PLAYING
                .store(next.as_ref().is_some_and(|t| t.playing), Ordering::Relaxed);
            self.last = Some((rev, Instant::now(), next));
        }
        let Some((_, _, item)) = &mut self.last else {
            return Ok(None);
        };
        Ok(item.as_mut().map(|t| {
            if known != t.id {
                return t.clone();
            }
            let image = t.cover.take();
            let data = t.clone();
            t.cover = image;
            data
        }))
    }
}
impl Drop for Cache {
    fn drop(&mut self) {
        self.detach();
        if let Some((m, id)) = self.manager.take() {
            let _ = m.RemoveCurrentSessionChanged(id);
        }
    }
}
