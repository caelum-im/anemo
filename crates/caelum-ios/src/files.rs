// SPDX-License-Identifier: AGPL-3.0-or-later
// Additional permission under AGPLv3 section 7: see LICENSE-EXCEPTION.md.

//! Files and pictures in and out of the app, through the system's pickers
//! and its share sheet, and the app's folder in Files.

use std::cell::RefCell;
use std::path::{Path, PathBuf};

use async_channel::{Receiver, Sender};
use block2::RcBlock;
use caelum_core::app;
use objc2::rc::Retained;
use objc2::runtime::{AnyObject, ProtocolObject};
use objc2::{DefinedClass, MainThreadMarker, MainThreadOnly, define_class, msg_send};
use objc2_core_foundation::{CGPoint, CGRect, CGSize};
use objc2_foundation::{
    NSArray, NSDictionary, NSNumber, NSObject, NSObjectProtocol, NSString, NSURL,
    NSURLIsExcludedFromBackupKey,
};
use objc2_ui_kit::{
    UIActivityViewController, UIAlertAction, UIAlertActionStyle, UIAlertController,
    UIAlertControllerStyle, UIDocumentPickerDelegate, UIDocumentPickerMode,
    UIDocumentPickerViewController, UIImagePickerController, UIImagePickerControllerDelegate,
    UIImagePickerControllerImageURL, UIImagePickerControllerInfoKey,
    UIImagePickerControllerMediaURL, UIImagePickerControllerSourceType,
    UINavigationControllerDelegate, UIPopoverArrowDirection, UIViewController,
};

use crate::plain::free_name;

/// The picked files, or an error for the user.
type Picked = Result<Vec<PathBuf>, String>;

/// Keeps what the app stores out of the backups of the device: another device
/// that is restored from one must not go on as this one, with its keys.
pub fn leave_out_of_backups(folder: &Path) {
    let Some(folder) = url(folder) else {
        return;
    };
    // SAFETY: that key takes a number.
    let done = unsafe {
        folder.setResourceValue_forKey_error(
            Some(&NSNumber::new_bool(true)),
            NSURLIsExcludedFromBackupKey,
        )
    };
    if let Err(e) = done {
        log::warn!("keeping the data out of backups: {e}");
    }
}

fn url(path: &Path) -> Option<Retained<NSURL>> {
    Some(NSURL::fileURLWithPath(&NSString::from_str(path.to_str()?)))
}

/// Puts a copy of the file into the app's folder in Files, and says where
/// that is. On any thread.
pub fn save(path: &Path, name: &str) -> Result<String, String> {
    let home = std::env::var_os("HOME").ok_or("this app has no folder")?;
    let folder = Path::new(&home).join("Documents");
    std::fs::create_dir_all(&folder)
        .and_then(|()| std::fs::copy(path, free_name(&folder, name)))
        .map_err(|e| e.to_string())?;
    Ok(format!("the {} folder in Files", app().name))
}

/// Shows what can be done with the file: opening it in another app, saving a
/// picture to Photos, sending it on.
pub fn share(path: &Path, _mime: &str) -> Result<(), String> {
    let (Some(main_thread), Some(url), Some(over)) = (MainThreadMarker::new(), url(path), top())
    else {
        return Err("nothing can be shown now".to_owned());
    };
    let items = NSArray::from_retained_slice(&[Retained::into_super(Retained::into_super(url))]);
    // SAFETY: a URL is among what it takes.
    let sheet = unsafe {
        UIActivityViewController::initWithActivityItems_applicationActivities(
            UIActivityViewController::alloc(main_thread),
            &items,
            None,
        )
    };
    present(&sheet, &over);
    Ok(())
}

/// Lets the user pick photos and videos, or files. See
/// [`caelum_ui::FilePicker`].
pub fn pick(several: bool) -> Receiver<Picked> {
    let (tell, picked) = async_channel::bounded(1);
    let (Some(main_thread), Some(over)) = (MainThreadMarker::new(), top()) else {
        return picked;
    };
    let picker = Picker::new(tell, main_thread);
    let choices = UIAlertController::alertControllerWithTitle_message_preferredStyle(
        None,
        None,
        UIAlertControllerStyle::ActionSheet,
        main_thread,
    );
    let choice = |title: &str, style, chosen: fn(&Picker, bool)| {
        let picker = picker.clone();
        let chosen = RcBlock::new(move |_| chosen(&picker, several));
        choices.addAction(&UIAlertAction::actionWithTitle_style_handler(
            Some(&NSString::from_str(title)),
            style,
            Some(&chosen),
            main_thread,
        ));
    };
    choice(
        "Photos and Videos",
        UIAlertActionStyle::Default,
        Picker::photos,
    );
    choice("Files", UIAlertActionStyle::Default, Picker::files);
    choice("Cancel", UIAlertActionStyle::Cancel, |picker, _| {
        picker.close();
    });
    // An earlier one may have been swiped away without an answer.
    if let Some(before) = ASKED.replace(Some(picker.clone())) {
        before.close();
    }
    present(&choices, &over);
    picked
}

/// What is in front, for something more to go over it.
fn top() -> Option<Retained<UIViewController>> {
    let mut top = crate::screen::window()?.rootViewController()?;
    while let Some(over) = top.presentedViewController() {
        if over.isBeingDismissed() {
            break;
        }
        top = over;
    }
    Some(top)
}

/// Shows `sheet` over what is there: from the bottom on a phone. An iPad makes
/// a popover of it, which needs a place to point at.
fn present(sheet: &UIViewController, over: &UIViewController) {
    if let (Some(popover), Some(view)) = (sheet.popoverPresentationController(), over.view()) {
        let size = view.bounds().size;
        popover.setSourceView(Some(&view));
        popover.setSourceRect(CGRect::new(
            CGPoint::new(size.width / 2., size.height / 2.),
            CGSize::ZERO,
        ));
        popover.setPermittedArrowDirections(UIPopoverArrowDirection::empty());
    }
    over.presentViewController_animated_completion(sheet, true, None);
}

thread_local! {
    /// The pickers do not keep what they tell. It lasts until the next one.
    static ASKED: RefCell<Option<Retained<Picker>>> = const { RefCell::new(None) };
}

define_class!(
    // SAFETY: NSObject asks nothing of its subclasses, and this one does not
    // implement `Drop`.
    #[unsafe(super(NSObject))]
    #[thread_kind = MainThreadOnly]
    #[name = "CaelumFilePicker"]
    #[ivars = Sender<Picked>]
    struct Picker;

    unsafe impl NSObjectProtocol for Picker {}

    unsafe impl UIDocumentPickerDelegate for Picker {
        #[unsafe(method(documentPicker:didPickDocumentsAtURLs:))]
        fn picked_files(&self, _: &UIDocumentPickerViewController, urls: &NSArray<NSURL>) {
            self.picked(urls.iter().filter_map(|url| path(&url)).collect());
        }

        #[unsafe(method(documentPickerWasCancelled:))]
        fn no_files(&self, _: &UIDocumentPickerViewController) {
            self.close();
        }
    }

    unsafe impl UINavigationControllerDelegate for Picker {}

    unsafe impl UIImagePickerControllerDelegate for Picker {
        #[unsafe(method(imagePickerController:didFinishPickingMediaWithInfo:))]
        fn picked_photo(
            &self,
            picker: &UIImagePickerController,
            info: &NSDictionary<UIImagePickerControllerInfoKey, AnyObject>,
        ) {
            // SAFETY: these names are UIKit's own.
            let keys = unsafe { [UIImagePickerControllerMediaURL, UIImagePickerControllerImageURL] };
            let file = keys.into_iter().find_map(|key| {
                let url = info.objectForKey(key)?.downcast::<NSURL>().ok()?;
                path(&url)
            });
            self.picked(file.into_iter().collect());
            picker.dismissViewControllerAnimated_completion(true, None);
        }

        #[unsafe(method(imagePickerControllerDidCancel:))]
        fn no_photo(&self, picker: &UIImagePickerController) {
            self.close();
            picker.dismissViewControllerAnimated_completion(true, None);
        }
    }
);

fn path(url: &NSURL) -> Option<PathBuf> {
    Some(url.path()?.to_string().into())
}

impl Picker {
    fn new(tell: Sender<Picked>, main_thread: MainThreadMarker) -> Retained<Self> {
        let this = Self::alloc(main_thread).set_ivars(tell);
        // SAFETY: `init` is NSObject's designated initializer.
        unsafe { msg_send![super(this), init] }
    }

    /// Shows the photos, one of which can be picked.
    fn photos(&self, _several: bool) {
        let library = UIImagePickerControllerSourceType::PhotoLibrary;
        let main_thread = self.mtm();
        let Some(over) = top() else {
            return self.close();
        };
        let picker = UIImagePickerController::new(main_thread);
        picker.setSourceType(library);
        // Videos too.
        if let Some(kinds) =
            UIImagePickerController::availableMediaTypesForSourceType(library, main_thread)
        {
            picker.setMediaTypes(&kinds);
        }
        // SAFETY: it is a delegate of both kinds.
        unsafe { picker.setDelegate(Some(self)) };
        present(&picker, &over);
    }

    fn files(&self, several: bool) {
        let Some(over) = top() else {
            return self.close();
        };
        // What replaced this needs a framework that iOS 12 lacks.
        let picker = UIDocumentPickerViewController::initWithDocumentTypes_inMode(
            UIDocumentPickerViewController::alloc(self.mtm()),
            &NSArray::from_retained_slice(&[NSString::from_str("public.item")]),
            // It copies them to where the app may read them.
            UIDocumentPickerMode::Import,
        );
        picker.setAllowsMultipleSelection(several);
        picker.setDelegate(Some(ProtocolObject::from_ref(self)));
        present(&picker, &over);
    }

    fn picked(&self, files: Vec<PathBuf>) {
        let answer = if files.is_empty() {
            Err("The system did not hand over the file.".to_owned())
        } else {
            Ok(files)
        };
        self.ivars().try_send(answer).ok();
        self.close();
    }

    /// Nothing more comes, which says that the user picked nothing.
    fn close(&self) {
        self.ivars().close();
    }
}
