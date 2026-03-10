use std::cell::Cell;
use std::collections::{HashMap, HashSet};
use std::ffi::{c_char, c_int, c_uint, c_void, CStr};
use std::fs::File;
use std::io::{self, Read, Write};
use std::mem;
use std::path::Path;
use std::ptr::{self, NonNull};
use std::sync::OnceLock;

use crate::util::fnv1a64;

const MAGIC: &[u8; 8] = b"SDCT0001";

#[repr(C)]
pub struct ZSTD_CCtx {
    _private: [u8; 0],
}

#[repr(C)]
pub struct ZSTD_CDict {
    _private: [u8; 0],
}

type ZstdCreateCCtxFn = unsafe extern "C" fn() -> *mut ZSTD_CCtx;
type ZstdFreeCCtxFn = unsafe extern "C" fn(cctx: *mut ZSTD_CCtx) -> usize;
type ZstdCreateCDictFn = unsafe extern "C" fn(
    dict_buffer: *const c_void,
    dict_size: usize,
    compression_level: c_int,
) -> *mut ZSTD_CDict;
type ZstdFreeCDictFn = unsafe extern "C" fn(cdict: *mut ZSTD_CDict) -> usize;
type ZstdCompressUsingCDictFn = unsafe extern "C" fn(
    cctx: *mut ZSTD_CCtx,
    dst: *mut c_void,
    dst_capacity: usize,
    src: *const c_void,
    src_size: usize,
    cdict: *const ZSTD_CDict,
) -> usize;
type ZstdCompressBoundFn = unsafe extern "C" fn(src_size: usize) -> usize;
type ZstdIsErrorFn = unsafe extern "C" fn(code: usize) -> c_uint;
type ZstdGetErrorNameFn = unsafe extern "C" fn(code: usize) -> *const c_char;

#[derive(Debug)]
struct ZstdApi {
    create_cctx: ZstdCreateCCtxFn,
    free_cctx: ZstdFreeCCtxFn,
    create_cdict: ZstdCreateCDictFn,
    free_cdict: ZstdFreeCDictFn,
    compress_using_cdict: ZstdCompressUsingCDictFn,
    compress_bound: ZstdCompressBoundFn,
    is_error: ZstdIsErrorFn,
    get_error_name: ZstdGetErrorNameFn,
}

#[cfg(all(unix, not(target_os = "macos")))]
#[link(name = "dl")]
extern "C" {}

#[cfg(unix)]
extern "C" {
    fn dlopen(filename: *const c_char, flags: c_int) -> *mut c_void;
    fn dlsym(handle: *mut c_void, symbol: *const c_char) -> *mut c_void;
    fn dlerror() -> *const c_char;
}

#[cfg(unix)]
const RTLD_LAZY: c_int = 0x1;
#[cfg(unix)]
const RTLD_LOCAL: c_int = 0x4;

#[cfg(target_os = "macos")]
const ZSTD_LIBRARY_NAMES: &[&[u8]] = &[b"libzstd.dylib\0"];
#[cfg(all(unix, not(target_os = "macos")))]
const ZSTD_LIBRARY_NAMES: &[&[u8]] = &[b"libzstd.so.1\0", b"libzstd.so\0", b"libzstd.dylib\0"];

#[derive(Debug, Clone)]
pub struct ZstdError {
    pub code: usize,
    pub message: String,
}

impl std::fmt::Display for ZstdError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "zstd error {}: {}", self.code, self.message)
    }
}

impl std::error::Error for ZstdError {}

fn loader_error(message: impl Into<String>) -> ZstdError {
    ZstdError {
        code: usize::MAX,
        message: message.into(),
    }
}

fn zstd_error(api: &ZstdApi, code: usize) -> ZstdError {
    let message = unsafe {
        let ptr = (api.get_error_name)(code);
        if ptr.is_null() {
            "unknown zstd error".to_string()
        } else {
            CStr::from_ptr(ptr).to_string_lossy().into_owned()
        }
    };
    ZstdError { code, message }
}

fn zstd_api() -> Result<&'static ZstdApi, ZstdError> {
    static API: OnceLock<Result<ZstdApi, ZstdError>> = OnceLock::new();
    match API.get_or_init(load_zstd_api) {
        Ok(api) => Ok(api),
        Err(error) => Err(error.clone()),
    }
}

#[cfg(unix)]
fn load_zstd_api() -> Result<ZstdApi, ZstdError> {
    let mut errors = Vec::new();
    for &name in ZSTD_LIBRARY_NAMES {
        let handle = unsafe { dlopen(name.as_ptr() as *const c_char, RTLD_LAZY | RTLD_LOCAL) };
        if handle.is_null() {
            errors.push(unsafe { dl_last_error() });
            continue;
        }
        match unsafe { load_zstd_api_from_handle(handle) } {
            Ok(api) => return Ok(api),
            Err(error) => errors.push(error.message),
        }
    }
    let detail = if errors.is_empty() {
        "dynamic loader returned no detail".to_string()
    } else {
        errors.join(" | ")
    };
    Err(loader_error(format!(
        "unable to load libzstd at runtime: {detail}"
    )))
}

#[cfg(not(unix))]
fn load_zstd_api() -> Result<ZstdApi, ZstdError> {
    Err(loader_error(
        "runtime libzstd loading is unsupported on this platform",
    ))
}

#[cfg(unix)]
unsafe fn load_zstd_api_from_handle(handle: *mut c_void) -> Result<ZstdApi, ZstdError> {
    Ok(ZstdApi {
        create_cctx: load_symbol(handle, b"ZSTD_createCCtx\0")?,
        free_cctx: load_symbol(handle, b"ZSTD_freeCCtx\0")?,
        create_cdict: load_symbol(handle, b"ZSTD_createCDict\0")?,
        free_cdict: load_symbol(handle, b"ZSTD_freeCDict\0")?,
        compress_using_cdict: load_symbol(handle, b"ZSTD_compress_usingCDict\0")?,
        compress_bound: load_symbol(handle, b"ZSTD_compressBound\0")?,
        is_error: load_symbol(handle, b"ZSTD_isError\0")?,
        get_error_name: load_symbol(handle, b"ZSTD_getErrorName\0")?,
    })
}

#[cfg(unix)]
unsafe fn load_symbol<T: Copy>(handle: *mut c_void, symbol: &[u8]) -> Result<T, ZstdError> {
    debug_assert_eq!(mem::size_of::<T>(), mem::size_of::<*mut c_void>());
    let ptr = dlsym(handle, symbol.as_ptr() as *const c_char);
    if ptr.is_null() {
        let name = String::from_utf8_lossy(&symbol[..symbol.len().saturating_sub(1)]).into_owned();
        return Err(loader_error(format!(
            "missing zstd symbol {name}: {}",
            dl_last_error()
        )));
    }
    Ok(mem::transmute_copy(&ptr))
}

#[cfg(unix)]
unsafe fn dl_last_error() -> String {
    let ptr = dlerror();
    if ptr.is_null() {
        "dynamic loader returned no detail".to_string()
    } else {
        CStr::from_ptr(ptr).to_string_lossy().into_owned()
    }
}

#[derive(Debug)]
struct PreparedCDict {
    ptr: NonNull<ZSTD_CDict>,
    api: &'static ZstdApi,
}

unsafe impl Send for PreparedCDict {}
unsafe impl Sync for PreparedCDict {}

impl PreparedCDict {
    fn new(bytes: &[u8], compression_level: i32) -> Result<Self, ZstdError> {
        let api = zstd_api()?;
        let ptr = unsafe {
            (api.create_cdict)(
                bytes.as_ptr() as *const c_void,
                bytes.len(),
                compression_level as c_int,
            )
        };
        let ptr = NonNull::new(ptr).ok_or_else(|| ZstdError {
            code: usize::MAX,
            message: "failed to allocate zstd CDict".to_string(),
        })?;
        Ok(Self { ptr, api })
    }
}

impl Drop for PreparedCDict {
    fn drop(&mut self) {
        unsafe {
            (self.api.free_cdict)(self.ptr.as_ptr());
        }
    }
}

struct ThreadLocalCCtx {
    ptr: Cell<*mut ZSTD_CCtx>,
}

impl ThreadLocalCCtx {
    const fn new() -> Self {
        Self {
            ptr: Cell::new(ptr::null_mut()),
        }
    }

    fn get_or_create(&self) -> Result<*mut ZSTD_CCtx, ZstdError> {
        let current = self.ptr.get();
        if !current.is_null() {
            return Ok(current);
        }
        let api = zstd_api()?;
        let created = unsafe { (api.create_cctx)() };
        if created.is_null() {
            return Err(ZstdError {
                code: usize::MAX,
                message: "failed to allocate zstd CCtx".to_string(),
            });
        }
        self.ptr.set(created);
        Ok(created)
    }
}

impl Drop for ThreadLocalCCtx {
    fn drop(&mut self) {
        let ptr = self.ptr.get();
        if !ptr.is_null() {
            if let Ok(api) = zstd_api() {
                unsafe {
                    (api.free_cctx)(ptr);
                }
            }
            self.ptr.set(ptr::null_mut());
        }
    }
}

thread_local! {
    static TLS_CCTX: ThreadLocalCCtx = ThreadLocalCCtx::new();
}

#[derive(Debug)]
pub struct DictionaryModel {
    bytes: Box<[u8]>,
    compression_level: i32,
    prepared: OnceLock<Result<PreparedCDict, ZstdError>>,
}

impl DictionaryModel {
    pub fn new(bytes: Vec<u8>, compression_level: i32) -> Self {
        Self {
            bytes: bytes.into_boxed_slice(),
            compression_level,
            prepared: OnceLock::new(),
        }
    }

    pub fn from_samples(samples: &[Vec<u8>], target_size: usize, compression_level: i32) -> Self {
        let bytes = train_raw_dictionary(samples, target_size);
        Self::new(bytes, compression_level)
    }

    pub fn bytes(&self) -> &[u8] {
        &self.bytes
    }

    pub fn score_ratio(&self, block: &[u8]) -> f32 {
        self.compression_ratio(block)
            .unwrap_or_else(|_| 1.0 - 0.25 * self.fallback_match_ratio(block))
    }

    pub fn compression_ratio(&self, block: &[u8]) -> Result<f32, ZstdError> {
        if block.is_empty() {
            return Ok(1.0);
        }
        let api = zstd_api()?;
        let prepared = match self
            .prepared
            .get_or_init(|| PreparedCDict::new(&self.bytes, self.compression_level))
        {
            Ok(prepared) => prepared,
            Err(error) => return Err(error.clone()),
        };

        let bound = unsafe { (api.compress_bound)(block.len()) };
        if unsafe { (api.is_error)(bound) } != 0 {
            return Err(zstd_error(api, bound));
        }
        let mut dst = vec![0u8; bound.max(64)];
        TLS_CCTX.with(|tls| {
            let cctx = tls.get_or_create()?;
            let written = unsafe {
                (api.compress_using_cdict)(
                    cctx,
                    dst.as_mut_ptr() as *mut c_void,
                    dst.len(),
                    block.as_ptr() as *const c_void,
                    block.len(),
                    prepared.ptr.as_ptr(),
                )
            };
            if unsafe { (api.is_error)(written) } != 0 {
                return Err(zstd_error(api, written));
            }
            Ok(written as f32 / block.len() as f32)
        })
    }

    pub fn fallback_match_ratio(&self, block: &[u8]) -> f32 {
        if block.len() < 8 || self.bytes.len() < 8 {
            return 0.0;
        }
        let mut dict_fingerprints = HashSet::new();
        for window in self.bytes.windows(8).step_by(2) {
            dict_fingerprints.insert(fnv1a64(window));
        }
        let mut total = 0usize;
        let mut hits = 0usize;
        for window in block.windows(8).step_by(2) {
            total += 1;
            if dict_fingerprints.contains(&fnv1a64(window)) {
                hits += 1;
            }
        }
        hits as f32 / total.max(1) as f32
    }

    pub fn write_to_path(&self, path: &Path) -> io::Result<()> {
        let mut file = File::create(path)?;
        file.write_all(MAGIC)?;
        file.write_all(&(self.compression_level as i32).to_le_bytes())?;
        let len = self.bytes.len() as u32;
        file.write_all(&len.to_le_bytes())?;
        file.write_all(&self.bytes)?;
        Ok(())
    }

    pub fn read_from_path(path: &Path) -> io::Result<Self> {
        let mut file = File::open(path)?;
        let mut magic = [0u8; 8];
        file.read_exact(&mut magic)?;
        if &magic != MAGIC {
            return Err(io::Error::new(
                io::ErrorKind::InvalidData,
                "invalid dictionary header",
            ));
        }
        let mut level_buf = [0u8; 4];
        let mut len_buf = [0u8; 4];
        file.read_exact(&mut level_buf)?;
        file.read_exact(&mut len_buf)?;
        let compression_level = i32::from_le_bytes(level_buf);
        let len = u32::from_le_bytes(len_buf) as usize;
        let mut bytes = vec![0u8; len];
        file.read_exact(&mut bytes)?;
        Ok(Self::new(bytes, compression_level))
    }
}

pub fn train_raw_dictionary(samples: &[Vec<u8>], target_size: usize) -> Vec<u8> {
    let gram_lengths = [8usize, 12, 16, 24, 32];
    let mut counts: HashMap<Vec<u8>, u32> = HashMap::new();

    for sample in samples {
        for &gram in &gram_lengths {
            if sample.len() < gram {
                continue;
            }
            for window in sample.windows(gram).step_by(4) {
                *counts.entry(window.to_vec()).or_insert(0) += 1;
            }
        }
    }

    let mut scored = counts
        .into_iter()
        .map(|(fragment, count)| {
            let score = count as usize * fragment.len();
            (fragment, score)
        })
        .collect::<Vec<_>>();
    scored.sort_by(|a, b| b.1.cmp(&a.1).then_with(|| b.0.len().cmp(&a.0.len())));

    let mut out = Vec::with_capacity(target_size.max(256));
    let mut seen = HashSet::new();

    for (fragment, _) in scored {
        if out.len() >= target_size {
            break;
        }
        let fp = fnv1a64(&fragment);
        if !seen.insert(fp) {
            continue;
        }
        let remaining = target_size.saturating_sub(out.len());
        if fragment.len() <= remaining {
            out.extend_from_slice(&fragment);
        } else {
            out.extend_from_slice(&fragment[..remaining]);
        }
    }

    if out.is_empty() {
        for sample in samples {
            let remaining = target_size.saturating_sub(out.len());
            if remaining == 0 {
                break;
            }
            let take = remaining.min(sample.len());
            out.extend_from_slice(&sample[..take]);
        }
    }

    if out.is_empty() {
        out.resize(target_size.max(64), 0);
    }

    out
}
