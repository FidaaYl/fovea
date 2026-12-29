use std::path::PathBuf;
use std::thread;

use crossbeam_channel::{Receiver, Sender, bounded};

use crate::core::decoder::decode_image;
use crate::core::scanner::scan_directory;
use crate::error::FoveaError;
use crate::models::{DecodedImage, ImageEntry};

#[derive(Debug)]
pub struct DecodeRequest {
    pub path: PathBuf,
    pub generation: u64,
    pub is_preload: bool,
}

#[derive(Debug)]
pub struct DecodeResponse {
    pub path: PathBuf,
    pub generation: u64,
    pub is_preload: bool,
    pub result: Result<DecodedImage, FoveaError>,
}

#[derive(Debug)]
pub struct ScanResponse {
    pub directory: PathBuf,
    pub entries: Vec<ImageEntry>,
}

/// Manages dedicated background threads for non-blocking image decoding and directory scanning.
pub struct WorkerPool {
    decode_tx: Sender<DecodeRequest>,
    decode_rx: Receiver<DecodeResponse>,
    preload_tx: Sender<DecodeRequest>,
    scan_tx: Sender<PathBuf>,
    scan_rx: Receiver<ScanResponse>,
}

impl WorkerPool {
    pub fn new() -> Self {
        let (decode_tx, decode_worker_rx) = bounded::<DecodeRequest>(32);
        let (preload_tx, preload_worker_rx) = bounded::<DecodeRequest>(16);
        let (res_tx, decode_rx) = bounded::<DecodeResponse>(48);

        let (scan_tx, scan_worker_rx) = bounded::<PathBuf>(8);
        let (scan_res_tx, scan_rx) = bounded::<ScanResponse>(8);

        // Dedicated primary decoder thread so active image never waits behind preloads.
        let primary_res_tx = res_tx.clone();
        let _ = thread::Builder::new()
            .name("fovea-decode-primary".into())
            .spawn(move || {
                while let Ok(req) = decode_worker_rx.recv() {
                    let result = decode_image(&req.path);
                    let _ = primary_res_tx.send(DecodeResponse {
                        path: req.path,
                        generation: req.generation,
                        is_preload: false,
                        result,
                    });
                }
            });

        // Dedicated preload decoder thread (low contention).
        let _ = thread::Builder::new()
            .name("fovea-decode-preload".into())
            .spawn(move || {
                while let Ok(req) = preload_worker_rx.recv() {
                    let result = decode_image(&req.path);
                    let _ = res_tx.send(DecodeResponse {
                        path: req.path,
                        generation: req.generation,
                        is_preload: true,
                        result,
                    });
                }
            });

        // Dedicated directory scanner thread.
        let _ = thread::Builder::new()
            .name("fovea-scanner".into())
            .spawn(move || {
                while let Ok(dir) = scan_worker_rx.recv() {
                    let entries = scan_directory(&dir);
                    let _ = scan_res_tx.send(ScanResponse {
                        directory: dir,
                        entries,
                    });
                }
            });

        Self {
            decode_tx,
            decode_rx,
            preload_tx,
            scan_tx,
            scan_rx,
        }
    }

    pub fn request_decode(&self, path: PathBuf, generation: u64) {
        let _ = self.decode_tx.try_send(DecodeRequest {
            path,
            generation,
            is_preload: false,
        });
    }

    pub fn request_preload(&self, path: PathBuf, generation: u64) {
        let _ = self.preload_tx.try_send(DecodeRequest {
            path,
            generation,
            is_preload: true,
        });
    }

    pub fn request_scan(&self, directory: PathBuf) {
        let _ = self.scan_tx.try_send(directory);
    }

    pub fn poll_decodes(&self) -> Vec<DecodeResponse> {
        let mut out = Vec::new();
        while let Ok(resp) = self.decode_rx.try_recv() {
            out.push(resp);
        }
        out
    }

    pub fn poll_scans(&self) -> Vec<ScanResponse> {
        let mut out = Vec::new();
        while let Ok(resp) = self.scan_rx.try_recv() {
            out.push(resp);
        }
        out
    }
}

impl Default for WorkerPool {
    fn default() -> Self {
        Self::new()
    }
}
