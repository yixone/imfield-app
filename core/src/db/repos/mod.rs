mod assets;
mod assets_uploading;

pub use assets::AssetsRepository;
pub use assets_uploading::AssetsUploadingRepository;

pub struct Repositories {
    pub assets: AssetsRepository,
    pub assets_uploading: AssetsUploadingRepository,
}
