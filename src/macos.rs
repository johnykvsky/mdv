//! macOS integration: handles "Open With" / double-click file events from Finder.
//!
//! Winit owns the NSApplicationDelegate, so we add an `application:openURLs:` method
//! to winit's delegate class at runtime. On a cold launch the document-open event
//! is dispatched before eframe's app creation callback runs, so a notification
//! observer for the first Apple Event installs the method just in time.

use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Mutex, OnceLock};

use objc2::ffi::class_addMethod;
use objc2::rc::{Retained, autoreleasepool};
use objc2::runtime::{AnyClass, AnyObject, Imp, Sel};
use objc2::{AnyThread, MainThreadMarker, define_class, msg_send, sel};
use objc2_foundation::{
    NSAppleEventManagerWillProcessFirstEventNotification, NSArray, NSNotification,
    NSNotificationCenter, NSObject, NSObjectProtocol, NSURL,
};

/// Private class name of winit's NSApplicationDelegate (checked against winit 0.30).
/// If a winit upgrade renames it, `install_delegate_handler` prints a warning and
/// Finder "Open With" stops working until this is updated.
const WINIT_DELEGATE_CLASS: &std::ffi::CStr = c"WinitApplicationDelegate";

/// Set once our `application:openURLs:` method has been added to winit's delegate.
static INSTALLED: AtomicBool = AtomicBool::new(false);

static PENDING_OPEN: Mutex<Vec<PathBuf>> = Mutex::new(Vec::new());

/// egui context used to wake the (reactive) event loop when Finder sends a file.
static EGUI_CTX: OnceLock<egui::Context> = OnceLock::new();

/// Registers the egui context so incoming open-document events trigger a repaint.
pub fn set_egui_context(ctx: &egui::Context) {
    let _ = EGUI_CTX.set(ctx.clone());
}

define_class!(
    #[unsafe(super(NSObject))]
    #[name = "MdvFirstAppleEventObserver"]
    #[ivars = ()]
    struct FirstEventObserver;

    impl FirstEventObserver {
        #[unsafe(method(handleFirstAppleEvent:))]
        fn handle_first_apple_event(&self, _notification: &NSNotification) {
            // The NSApplication delegate exists by now; patch it before the
            // pending open-document event is dispatched.
            install_delegate_handler();
        }
    }

    unsafe impl NSObjectProtocol for FirstEventObserver {}
);

impl FirstEventObserver {
    fn new() -> Retained<Self> {
        let this = Self::alloc().set_ivars(());
        unsafe { msg_send![super(this), init] }
    }
}

/// Observes the first Apple Event so a document opened during cold launch is not lost.
/// Must be called on the main thread before the event loop starts.
pub fn install_event_handler() {
    if MainThreadMarker::new().is_none() {
        return;
    }
    let observer = FirstEventObserver::new();
    let observer_obj: &AnyObject = (*observer).as_ref();
    let center = NSNotificationCenter::defaultCenter();
    let name = unsafe { NSAppleEventManagerWillProcessFirstEventNotification };
    unsafe {
        center.addObserver_selector_name_object(
            observer_obj,
            sel!(handleFirstAppleEvent:),
            Some(name),
            None,
        );
    }
    // NSNotificationCenter does not retain observers; keep it alive for the process.
    std::mem::forget(observer);
}

/// Adds an `application:openURLs:` handler to winit's application delegate class.
/// Must be called on the main thread.
pub fn install_delegate_handler() {
    if MainThreadMarker::new().is_none() {
        return;
    }
    match AnyClass::get(WINIT_DELEGATE_CLASS) {
        Some(cls) => install_on_class(cls),
        None => eprintln!(
            "mdv: winit delegate class {WINIT_DELEGATE_CLASS:?} not found; \
             opening files from Finder will not work (winit changed?)"
        ),
    }
}

unsafe extern "C-unwind" fn application_open_urls(
    _this: &AnyObject,
    _cmd: Sel,
    _application: &AnyObject,
    urls: &NSArray<NSURL>,
) {
    for url in urls.iter() {
        let path = autoreleasepool(|pool| {
            url.path()
                .map(|path| unsafe { path.to_str(pool) }.to_string())
        });
        if let Some(path) = path {
            PENDING_OPEN.lock().unwrap().push(PathBuf::from(path));
        }
    }
    // eframe only repaints on input; wake it so the queued file is opened now.
    if let Some(ctx) = EGUI_CTX.get() {
        ctx.request_repaint();
    }
}

fn install_on_class(cls: &AnyClass) {
    let sel = sel!(application:openURLs:);
    if cls.instance_method(sel).is_some() {
        // Called twice (first-event observer + app creation), or winit now implements
        // it itself, in which case our queue would never be filled.
        if !INSTALLED.swap(true, Ordering::Relaxed) {
            eprintln!(
                "mdv: winit delegate already handles application:openURLs:; \
                 opening files from Finder may not reach mdv (winit changed?)"
            );
        }
        return;
    }
    // SAFETY: The method takes (self, _cmd, NSApplication*, NSArray<NSURL>*) and returns void.
    let imp: Imp = unsafe { std::mem::transmute(application_open_urls as *const ()) };
    let cls_ptr = cls as *const AnyClass as *mut AnyClass;
    let added = unsafe { class_addMethod(cls_ptr, sel, imp, c"v@:@@".as_ptr()) };
    if added.as_bool() {
        INSTALLED.store(true, Ordering::Relaxed);
    } else {
        eprintln!("mdv: failed to add application:openURLs: to winit's delegate");
    }
}

/// Returns and clears any file paths received from Finder since the last call.
pub fn take_pending_open() -> Vec<PathBuf> {
    std::mem::take(&mut *PENDING_OPEN.lock().unwrap())
}
