mod assets;
mod files;
mod sidecars;

pub use assets::AssetsDbRepository;
pub use files::FilesDbRepository;
pub use sidecars::SidecarsDbRepository;

pub struct DbRepositories {
    pub assets: AssetsDbRepository,
    pub files: FilesDbRepository,
    pub sidecars: SidecarsDbRepository,
}
