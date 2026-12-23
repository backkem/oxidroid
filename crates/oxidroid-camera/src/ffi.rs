//! The crate's one module of unsafe code: what it calls of Android's native camera and image
//! interfaces, declared by hand, and a safe surface over it.
//!
//! Every declaration names the NDK header it is written from; all are of API 24. The layouts are LP64
//! (arm64). What was read of each, and under which licence: `LINEAGE.md`, at the repository's root.
//!
//! What is safe to rely on, and why:
//! - Each object here is made by one call and freed by one, which its type makes in `Drop`; the types
//!   that need another one alive borrow it or are dropped before it ([`crate::Camera`] says the order).
//! - Android calls the callbacks on threads of its own, late ones perhaps after a close. They are given
//!   a number, not a pointer (`open::SINKS`), so a late one finds nothing.
//! - A reader given to the image callback is alive during it: `open::Camera` lets no closure run on
//!   before it frees the reader, and [`Waiting`] is used only while the closure's place is held.
//! - An `AImage`'s bytes are valid until `AImage_delete`; [`crate::Grey`] borrows them for the
//!   closure's call, which ends before it.

#![allow(non_camel_case_types, non_snake_case)]

use std::ffi::{CStr, CString, c_char, c_int, c_void};
use std::marker::PhantomData;
use std::ptr::{NonNull, null, null_mut};

use crate::open::{About, frame_waits, lost};
use crate::{Error, Facing, Grey, Lost};

// ---------------------------------------------------------------------------------------------
// The declarations.

enum ACameraManager {}
enum ACameraDevice {}
enum ACameraMetadata {}
enum ACameraCaptureSession {}
enum ACaptureSessionOutputContainer {}
enum ACaptureSessionOutput {}
enum ACaptureRequest {}
enum ACameraOutputTarget {}
enum ANativeWindow {}
enum AImageReader {}
enum AImage {}

/// `camera_status_t` (`NdkCameraError.h`), an enum of C's `int`.
type camera_status_t = c_int;
/// `media_status_t` (`NdkMediaError.h`), the same.
type media_status_t = c_int;

const ACAMERA_ERROR_CAMERA_IN_USE: camera_status_t = -10010;
const ACAMERA_ERROR_MAX_CAMERA_IN_USE: camera_status_t = -10011;
const ACAMERA_ERROR_CAMERA_DISABLED: camera_status_t = -10012;
const ACAMERA_ERROR_PERMISSION_DENIED: camera_status_t = -10013;

/// `NdkCameraMetadataTags.h`: a section's number in the high half, an entry's in the low.
const ACAMERA_LENS_FACING: u32 = (8 << 16) + 5;
const ACAMERA_SCALER_AVAILABLE_STREAM_CONFIGURATIONS: u32 = (13 << 16) + 10;
const ACAMERA_SENSOR_ORIENTATION: u32 = (14 << 16) + 14;
const ACAMERA_LENS_FACING_FRONT: u8 = 0;
const ACAMERA_LENS_FACING_BACK: u8 = 1;
const ACAMERA_SCALER_AVAILABLE_STREAM_CONFIGURATIONS_OUTPUT: i32 = 0;

/// `NdkCameraMetadata.h`.
const ACAMERA_TYPE_BYTE: u8 = 0;
const ACAMERA_TYPE_INT32: u8 = 1;

/// `ACameraDevice_request_template` (`NdkCameraDevice.h`).
const TEMPLATE_PREVIEW: c_int = 1;

/// `AIMAGE_FORMAT_YUV_420_888` (`NdkImage.h`): plane 0 is Y, a byte a pixel.
const AIMAGE_FORMAT_YUV_420_888: i32 = 0x23;

/// `ACameraIdList` (`NdkCameraDevice.h`).
#[repr(C)]
struct ACameraIdList {
    numCameras: c_int,
    cameraIds: *const *const c_char,
}

/// `ACameraMetadata_const_entry` (`NdkCameraMetadata.h`); its union holds one pointer.
#[repr(C)]
struct ACameraMetadata_const_entry {
    tag: u32,
    r#type: u8,
    count: u32,
    data: *const c_void,
}

/// `ACameraDevice_StateCallbacks` (`NdkCameraDevice.h`). The last is read only for a camera opened
/// shared, but the structure has it.
#[repr(C)]
struct ACameraDevice_StateCallbacks {
    context: *mut c_void,
    onDisconnected: Option<unsafe extern "C" fn(*mut c_void, *mut ACameraDevice)>,
    onError: Option<unsafe extern "C" fn(*mut c_void, *mut ACameraDevice, c_int)>,
    onClientSharedAccessPriorityChanged:
        Option<unsafe extern "C" fn(*mut c_void, *mut ACameraDevice, bool)>,
}

type SessionState = unsafe extern "C" fn(*mut c_void, *mut ACameraCaptureSession);

/// `ACameraCaptureSession_stateCallbacks` (`NdkCameraCaptureSession.h`).
#[repr(C)]
struct ACameraCaptureSession_stateCallbacks {
    context: *mut c_void,
    onClosed: Option<SessionState>,
    onReady: Option<SessionState>,
    onActive: Option<SessionState>,
}

/// `AImageReader_ImageListener` (`NdkImageReader.h`).
#[repr(C)]
struct AImageReader_ImageListener {
    context: *mut c_void,
    onImageAvailable: Option<unsafe extern "C" fn(*mut c_void, *mut AImageReader)>,
}

#[link(name = "camera2ndk")]
unsafe extern "C" {
    // NdkCameraManager.h
    fn ACameraManager_create() -> *mut ACameraManager;
    fn ACameraManager_delete(manager: *mut ACameraManager);
    fn ACameraManager_getCameraIdList(
        manager: *mut ACameraManager,
        list: *mut *mut ACameraIdList,
    ) -> camera_status_t;
    fn ACameraManager_deleteCameraIdList(list: *mut ACameraIdList);
    fn ACameraManager_getCameraCharacteristics(
        manager: *mut ACameraManager,
        id: *const c_char,
        characteristics: *mut *mut ACameraMetadata,
    ) -> camera_status_t;
    fn ACameraManager_openCamera(
        manager: *mut ACameraManager,
        id: *const c_char,
        callback: *mut ACameraDevice_StateCallbacks,
        device: *mut *mut ACameraDevice,
    ) -> camera_status_t;

    // NdkCameraMetadata.h
    fn ACameraMetadata_getConstEntry(
        metadata: *const ACameraMetadata,
        tag: u32,
        entry: *mut ACameraMetadata_const_entry,
    ) -> camera_status_t;
    fn ACameraMetadata_free(metadata: *mut ACameraMetadata);

    // NdkCameraDevice.h
    fn ACameraDevice_close(device: *mut ACameraDevice) -> camera_status_t;
    fn ACameraDevice_createCaptureRequest(
        device: *const ACameraDevice,
        template: c_int,
        request: *mut *mut ACaptureRequest,
    ) -> camera_status_t;
    fn ACaptureSessionOutputContainer_create(
        container: *mut *mut ACaptureSessionOutputContainer,
    ) -> camera_status_t;
    fn ACaptureSessionOutputContainer_free(container: *mut ACaptureSessionOutputContainer);
    fn ACaptureSessionOutputContainer_add(
        container: *mut ACaptureSessionOutputContainer,
        output: *const ACaptureSessionOutput,
    ) -> camera_status_t;
    fn ACaptureSessionOutput_create(
        window: *mut ANativeWindow,
        output: *mut *mut ACaptureSessionOutput,
    ) -> camera_status_t;
    fn ACaptureSessionOutput_free(output: *mut ACaptureSessionOutput);
    fn ACameraDevice_createCaptureSession(
        device: *mut ACameraDevice,
        outputs: *const ACaptureSessionOutputContainer,
        callbacks: *const ACameraCaptureSession_stateCallbacks,
        session: *mut *mut ACameraCaptureSession,
    ) -> camera_status_t;

    // NdkCaptureRequest.h
    fn ACameraOutputTarget_create(
        window: *mut ANativeWindow,
        output: *mut *mut ACameraOutputTarget,
    ) -> camera_status_t;
    fn ACameraOutputTarget_free(output: *mut ACameraOutputTarget);
    fn ACaptureRequest_addTarget(
        request: *mut ACaptureRequest,
        output: *const ACameraOutputTarget,
    ) -> camera_status_t;
    fn ACaptureRequest_free(request: *mut ACaptureRequest);

    // NdkCameraCaptureSession.h. The callbacks may be none, and are.
    fn ACameraCaptureSession_setRepeatingRequest(
        session: *mut ACameraCaptureSession,
        callbacks: *mut c_void,
        count: c_int,
        requests: *mut *mut ACaptureRequest,
        sequence: *mut c_int,
    ) -> camera_status_t;
    fn ACameraCaptureSession_stopRepeating(session: *mut ACameraCaptureSession) -> camera_status_t;
    fn ACameraCaptureSession_close(session: *mut ACameraCaptureSession);
}

#[link(name = "mediandk")]
unsafe extern "C" {
    // NdkImageReader.h
    fn AImageReader_new(
        width: i32,
        height: i32,
        format: i32,
        max_images: i32,
        reader: *mut *mut AImageReader,
    ) -> media_status_t;
    fn AImageReader_delete(reader: *mut AImageReader);
    fn AImageReader_getWindow(
        reader: *mut AImageReader,
        window: *mut *mut ANativeWindow,
    ) -> media_status_t;
    fn AImageReader_setImageListener(
        reader: *mut AImageReader,
        listener: *mut AImageReader_ImageListener,
    ) -> media_status_t;
    fn AImageReader_acquireLatestImage(
        reader: *mut AImageReader,
        image: *mut *mut AImage,
    ) -> media_status_t;

    // NdkImage.h
    fn AImage_delete(image: *mut AImage);
    fn AImage_getWidth(image: *const AImage, width: *mut i32) -> media_status_t;
    fn AImage_getHeight(image: *const AImage, height: *mut i32) -> media_status_t;
    fn AImage_getTimestamp(image: *const AImage, ns: *mut i64) -> media_status_t;
    fn AImage_getPlaneRowStride(
        image: *const AImage,
        plane: c_int,
        stride: *mut i32,
    ) -> media_status_t;
    fn AImage_getPlaneData(
        image: *const AImage,
        plane: c_int,
        data: *mut *mut u8,
        len: *mut c_int,
    ) -> media_status_t;
}

// ---------------------------------------------------------------------------------------------
// The safe surface.

/// What a step's status means.
fn check(step: &'static str, status: c_int) -> Result<(), Error> {
    match status {
        0 => Ok(()),
        ACAMERA_ERROR_PERMISSION_DENIED => Err(Error::NotAllowed),
        ACAMERA_ERROR_CAMERA_IN_USE | ACAMERA_ERROR_MAX_CAMERA_IN_USE => Err(Error::InUse),
        ACAMERA_ERROR_CAMERA_DISABLED => Err(Error::Disabled),
        s => Err(Error::Failed(step, s)),
    }
}

/// Runs the `step` that makes a `T` through its out-pointer.
fn made<T>(
    step: &'static str,
    make: impl FnOnce(*mut *mut T) -> c_int,
) -> Result<NonNull<T>, Error> {
    let mut out = null_mut();
    check(step, make(&raw mut out))?;
    NonNull::new(out).ok_or(Error::Failed(step, 0))
}

/// Android's camera manager, for the calls before a camera is open.
pub(crate) struct Manager(NonNull<ACameraManager>);

impl Manager {
    pub(crate) fn new() -> Result<Self, Error> {
        // SAFETY: takes nothing.
        let manager = unsafe { ACameraManager_create() };
        NonNull::new(manager)
            .map(Self)
            .ok_or(Error::Failed("ACameraManager_create", 0))
    }

    /// The names of the cameras there are.
    pub(crate) fn ids(&self) -> Result<Vec<CString>, Error> {
        let list = made("ACameraManager_getCameraIdList", |out| {
            // SAFETY: the manager is alive; `out` is a place for the list.
            unsafe { ACameraManager_getCameraIdList(self.0.as_ptr(), out) }
        })?;
        // SAFETY: the list is Android's until it is given back below; it holds `numCameras`
        // C strings, or none (and then perhaps a null array).
        let ids = unsafe {
            let ACameraIdList {
                numCameras,
                cameraIds,
            } = list.read();
            (0..usize::try_from(numCameras).unwrap_or(0))
                .map(|i| CStr::from_ptr(*cameraIds.add(i)).to_owned())
                .collect()
        };
        // SAFETY: the list came from the call above and is used no more.
        unsafe { ACameraManager_deleteCameraIdList(list.as_ptr()) };
        Ok(ids)
    }

    /// What Android says of the camera `id`.
    pub(crate) fn about(&self, id: &CStr) -> Result<About, Error> {
        let said = made("ACameraManager_getCameraCharacteristics", |out| {
            // SAFETY: the manager and the name are alive; `out` is a place for the answer.
            unsafe { ACameraManager_getCameraCharacteristics(self.0.as_ptr(), id.as_ptr(), out) }
        })?;
        let facing = match entry::<u8>(said, ACAMERA_LENS_FACING, ACAMERA_TYPE_BYTE).first() {
            Some(&ACAMERA_LENS_FACING_BACK) => Facing::Back,
            Some(&ACAMERA_LENS_FACING_FRONT) => Facing::Front,
            _ => Facing::External,
        };
        let turn = entry::<i32>(said, ACAMERA_SENSOR_ORIENTATION, ACAMERA_TYPE_INT32)
            .first()
            .and_then(|&t| u32::try_from(t).ok())
            .unwrap_or(0);
        // Each four numbers: a format, a width, a height, and whether it is an output.
        let sizes = entry::<i32>(
            said,
            ACAMERA_SCALER_AVAILABLE_STREAM_CONFIGURATIONS,
            ACAMERA_TYPE_INT32,
        )
        .as_chunks::<4>()
        .0
        .iter()
        .filter(|c| {
            c[0] == AIMAGE_FORMAT_YUV_420_888
                && c[3] == ACAMERA_SCALER_AVAILABLE_STREAM_CONFIGURATIONS_OUTPUT
        })
        .map(|c| (c[1], c[2]))
        .collect();
        // SAFETY: the answer came from the call above; what was read of it is copied.
        unsafe { ACameraMetadata_free(said.as_ptr()) };
        Ok(About {
            facing,
            turn,
            sizes,
        })
    }

    /// Opens the camera `id`; what happens to it is told to the closure `key`.
    pub(crate) fn open(&self, id: &CStr, key: usize) -> Result<Device, Error> {
        // Kept as long as the device: the header does not say that Android copies it.
        let mut callbacks = Box::new(ACameraDevice_StateCallbacks {
            context: std::ptr::without_provenance_mut(key),
            onDisconnected: Some(on_disconnected),
            onError: Some(on_error),
            onClientSharedAccessPriorityChanged: None,
        });
        let device = made("ACameraManager_openCamera", |out| {
            // SAFETY: the manager, the name and the callbacks are alive; `out` is a place for the
            // device.
            unsafe {
                ACameraManager_openCamera(self.0.as_ptr(), id.as_ptr(), &raw mut *callbacks, out)
            }
        })?;
        Ok(Device {
            device,
            _callbacks: callbacks,
        })
    }
}

impl Drop for Manager {
    fn drop(&mut self) {
        // SAFETY: made by `ACameraManager_create`, deleted once.
        unsafe { ACameraManager_delete(self.0.as_ptr()) }
    }
}

/// The values of `tag`, copied; none when it is not there or not of type `kind`, which is `T`'s.
fn entry<T: Copy>(said: NonNull<ACameraMetadata>, tag: u32, kind: u8) -> Vec<T> {
    let mut e = ACameraMetadata_const_entry {
        tag: 0,
        r#type: 0,
        count: 0,
        data: null(),
    };
    // SAFETY: the metadata is alive (the callers free it later); `e` is a place for the entry.
    let status = unsafe { ACameraMetadata_getConstEntry(said.as_ptr(), tag, &raw mut e) };
    if status != 0 || e.r#type != kind || e.count == 0 || e.data.is_null() {
        return Vec::new();
    }
    // SAFETY: Android says there are `count` values of that type there, for as long as the
    // metadata lives; the callers name `T` by the type.
    unsafe { std::slice::from_raw_parts(e.data.cast::<T>(), e.count as usize) }.to_vec()
}

/// An open camera.
pub(crate) struct Device {
    device: NonNull<ACameraDevice>,
    _callbacks: Box<ACameraDevice_StateCallbacks>,
}

// SAFETY: the NDK's camera objects may be used from any thread.
unsafe impl Send for Device {}

impl Drop for Device {
    fn drop(&mut self) {
        // SAFETY: opened once, closed once, before its callbacks' box goes.
        unsafe { ACameraDevice_close(self.device.as_ptr()) };
    }
}

unsafe extern "C" fn on_disconnected(context: *mut c_void, _: *mut ACameraDevice) {
    lost(context.addr(), Lost::Taken);
}

unsafe extern "C" fn on_error(context: *mut c_void, _: *mut ACameraDevice, error: c_int) {
    lost(context.addr(), Lost::Failed(error));
}

/// Where frames go: a queue of images a program can read.
pub(crate) struct Reader(NonNull<AImageReader>);

// SAFETY: the reader locks itself; its functions may be called from any thread.
unsafe impl Send for Reader {}

impl Reader {
    /// A reader of frames of `size` that holds `max`; each one's coming is told to the closure `key`.
    pub(crate) fn new((width, height): (i32, i32), max: i32, key: usize) -> Result<Self, Error> {
        let reader = Self(made("AImageReader_new", |out| {
            // SAFETY: `out` is a place for the reader.
            unsafe { AImageReader_new(width, height, AIMAGE_FORMAT_YUV_420_888, max, out) }
        })?);
        let mut listener = AImageReader_ImageListener {
            context: std::ptr::without_provenance_mut(key),
            onImageAvailable: Some(on_image),
        };
        // SAFETY: the reader is alive and copies the listener.
        let status = unsafe { AImageReader_setImageListener(reader.0.as_ptr(), &raw mut listener) };
        check("AImageReader_setImageListener", status)?;
        Ok(reader)
    }

    /// The window the camera writes to: the reader's own, alive as long as it.
    fn window(&self) -> Result<NonNull<ANativeWindow>, Error> {
        made("AImageReader_getWindow", |out| {
            // SAFETY: the reader is alive; `out` is a place for the window.
            unsafe { AImageReader_getWindow(self.0.as_ptr(), out) }
        })
    }
}

impl Drop for Reader {
    fn drop(&mut self) {
        // SAFETY: the reader is alive: first no more callbacks, then its end, once.
        unsafe {
            AImageReader_setImageListener(self.0.as_ptr(), null_mut());
            AImageReader_delete(self.0.as_ptr());
        }
    }
}

unsafe extern "C" fn on_image(context: *mut c_void, reader: *mut AImageReader) {
    if let Some(reader) = NonNull::new(reader) {
        frame_waits(context.addr(), &Waiting(reader, PhantomData));
    }
}

/// The reader an image waits in, during its callback.
pub(crate) struct Waiting<'a>(NonNull<AImageReader>, PhantomData<&'a Reader>);

impl Waiting<'_> {
    /// The newest frame, handed to `see` and given back; older ones go. Nothing when there is none
    /// (a callback before took it) or it cannot be read.
    pub(crate) fn newest(&self, see: impl FnOnce(Grey<'_>)) {
        let Ok(image) = made("AImageReader_acquireLatestImage", |out| {
            // SAFETY: the reader is alive during its callback; `out` is a place for the image.
            unsafe { AImageReader_acquireLatestImage(self.0.as_ptr(), out) }
        }) else {
            return;
        };
        if let Some(grey) = grey(image) {
            see(grey);
        }
        // SAFETY: acquired above, given back once; what borrowed its bytes has returned.
        unsafe { AImage_delete(image.as_ptr()) }
    }
}

/// The Y plane of `image`, borrowed for as long as the caller keeps the image.
fn grey<'a>(image: NonNull<AImage>) -> Option<Grey<'a>> {
    let image = image.as_ptr();
    let (mut width, mut height, mut stride, mut time_ns) = (0, 0, 0, 0);
    let (mut data, mut len) = (null_mut(), 0);
    // SAFETY: the image is alive (`newest` deletes it later); each call has a place for its answer.
    let read = unsafe {
        AImage_getWidth(image, &raw mut width) == 0
            && AImage_getHeight(image, &raw mut height) == 0
            && AImage_getTimestamp(image, &raw mut time_ns) == 0
            && AImage_getPlaneRowStride(image, 0, &raw mut stride) == 0
            && AImage_getPlaneData(image, 0, &raw mut data, &raw mut len) == 0
    };
    if !read || data.is_null() {
        return None;
    }
    let n = |v: i32| usize::try_from(v).ok();
    // SAFETY: Android says `len` bytes are there until the image is deleted.
    let bytes = unsafe { std::slice::from_raw_parts(data.cast_const(), n(len)?) };
    // `YUV_420_888`'s plane 0 has a pixel a byte (`AImage_getPlanePixelStride` is 1 by its header).
    Grey::new(bytes, (n(width)?, n(height)?), n(stride)?, time_ns)
}

/// An object freed by the function it is kept with.
struct Freed<T>(NonNull<T>, unsafe extern "C" fn(*mut T));

impl<T> Freed<T> {
    /// What `make` makes, to be freed by `free`: the function the header pairs with it.
    fn new(
        step: &'static str,
        free: unsafe extern "C" fn(*mut T),
        make: impl FnOnce(*mut *mut T) -> c_int,
    ) -> Result<Self, Error> {
        made(step, make).map(|p| Self(p, free))
    }

    fn ptr(&self) -> *mut T {
        self.0.as_ptr()
    }
}

impl<T> Drop for Freed<T> {
    fn drop(&mut self) {
        // SAFETY: made by the call its freeing belongs to, freed once.
        unsafe { (self.1)(self.0.as_ptr()) }
    }
}

/// A session that takes frames one after another into a [`Reader`], until dropped.
pub(crate) struct Repeating {
    // The session first: it ends before what it was made of.
    session: Freed<ACameraCaptureSession>,
    _request: Freed<ACaptureRequest>,
    _target: Freed<ACameraOutputTarget>,
    _outputs: Freed<ACaptureSessionOutputContainer>,
    _output: Freed<ACaptureSessionOutput>,
}

// SAFETY: as for `Device`.
unsafe impl Send for Repeating {}

unsafe extern "C" fn nothing(_: *mut c_void, _: *mut ACameraCaptureSession) {}

/// What a session's states are told to: nobody.
struct Unheard(ACameraCaptureSession_stateCallbacks);
// SAFETY: its context is null and is not used.
unsafe impl Sync for Unheard {}
static UNHEARD: Unheard = Unheard(ACameraCaptureSession_stateCallbacks {
    context: null_mut(),
    onClosed: Some(nothing),
    onReady: Some(nothing),
    onActive: Some(nothing),
});

impl Repeating {
    /// Has `device` take frames into `reader`. The caller drops what this returns before either.
    pub(crate) fn start(device: &Device, reader: &Reader) -> Result<Self, Error> {
        let window = reader.window()?.as_ptr();
        let device = device.device.as_ptr();
        // The device and the reader, whose window it is, are alive in here, and so is each object made.
        let output = Freed::new(
            "ACaptureSessionOutput_create",
            ACaptureSessionOutput_free,
            // SAFETY: what is passed is alive; `out` is a place for the one made.
            |out| unsafe { ACaptureSessionOutput_create(window, out) },
        )?;
        let outputs = Freed::new(
            "ACaptureSessionOutputContainer_create",
            ACaptureSessionOutputContainer_free,
            // SAFETY: what is passed is alive; `out` is a place for the one made.
            |out| unsafe { ACaptureSessionOutputContainer_create(out) },
        )?;
        // SAFETY: what is passed is alive.
        check("ACaptureSessionOutputContainer_add", unsafe {
            ACaptureSessionOutputContainer_add(outputs.ptr(), output.ptr())
        })?;
        let target = Freed::new(
            "ACameraOutputTarget_create",
            ACameraOutputTarget_free,
            // SAFETY: what is passed is alive; `out` is a place for the one made.
            |out| unsafe { ACameraOutputTarget_create(window, out) },
        )?;
        let request = Freed::new(
            "ACameraDevice_createCaptureRequest",
            ACaptureRequest_free,
            // SAFETY: what is passed is alive; `out` is a place for the one made.
            |out| unsafe { ACameraDevice_createCaptureRequest(device, TEMPLATE_PREVIEW, out) },
        )?;
        // SAFETY: what is passed is alive.
        check("ACaptureRequest_addTarget", unsafe {
            ACaptureRequest_addTarget(request.ptr(), target.ptr())
        })?;
        let session = Freed::new(
            "ACameraDevice_createCaptureSession",
            ACameraCaptureSession_close,
            // SAFETY: what is passed is alive; `out` is a place for the one made.
            |out| unsafe {
                ACameraDevice_createCaptureSession(device, outputs.ptr(), &raw const UNHEARD.0, out)
            },
        )?;
        let mut requests = [request.ptr()];
        // SAFETY: what is passed is alive.
        check("ACameraCaptureSession_setRepeatingRequest", unsafe {
            ACameraCaptureSession_setRepeatingRequest(
                session.ptr(),
                null_mut(),
                1,
                requests.as_mut_ptr(),
                null_mut(),
            )
        })?;
        Ok(Self {
            session,
            _request: request,
            _target: target,
            _outputs: outputs,
            _output: output,
        })
    }
}

impl Drop for Repeating {
    fn drop(&mut self) {
        // SAFETY: the session is alive until its field is dropped, after this. A camera that is lost
        // refuses, which changes nothing.
        unsafe { ACameraCaptureSession_stopRepeating(self.session.ptr()) };
    }
}
