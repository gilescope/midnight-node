use std::collections::HashMap;

use super::build::ImageBuildOutputCompression;

/// Consumable Configuration for the Buildkit Registry exporter. Exports the build result into a container image, and pushes it to the specified registry.
///
/// More details: <https://docs.docker.com/build/exporters/image-registry/>
#[derive(Debug, Clone, Default, PartialEq)]
pub struct ImageRegistryOutput {
    pub(crate) name: String,
    pub(crate) push: bool,
    pub(crate) push_by_digest: bool,
    pub(crate) insecure_registry: bool,
    pub(crate) dangling_name_prefix: String,
    pub(crate) name_canonical: bool,
    pub(crate) compression: ImageBuildOutputCompression,
    pub(crate) compression_level: Option<u8>,
    pub(crate) force_compression: bool,
    pub(crate) oci_mediatypes: bool,
    pub(crate) unpack: bool,
    pub(crate) store: bool,
    pub(crate) annotation: HashMap<String, String>,
}

impl ImageRegistryOutput {
    /// Creates a Builder instance for the [`ImageRegistryOutput`] Registry exporter
    /// configuration instance.
    pub fn builder(name: &str) -> ImageRegistryOutputBuilder { unreachable!() 

}

    fn new(name: &str) -> Self { unreachable!() 




}

    pub(crate) fn into_map(self) -> HashMap<String, String> { unreachable!() 






















































}
}

/// Builder instance for the [`ImageRegistryOutput`] Registry exporter configuration instance.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct ImageRegistryOutputBuilder {
    inner: ImageRegistryOutput,
}

impl ImageRegistryOutputBuilder {
    /// Creates a Builder instance for the [`ImageRegistryOutput`] Registry exporter
    /// configuration instance.
    pub fn new(name: &str) -> Self { unreachable!() 






}

    /// Push after creating the image.
    pub fn push(mut self, push: bool) -> Self { unreachable!() 


}

    /// Push image without name.
    pub fn push_by_digest(mut self, push_by_digest: bool) -> Self { unreachable!() 


}

    /// Allow pushing to insecure registry.
    pub fn insecure_registry(mut self, insecure_registry: bool) -> Self { unreachable!() 


}

    /// Name image with `prefix@<digest>`, used for anonymous images
    pub fn dangling_name_prefix(mut self, dangling_name_prefix: &str) -> Self { unreachable!() 


}

    /// Add additional canonical name `name@<digest>`
    pub fn name_canonical(mut self, name_canonical: bool) -> Self { unreachable!() 


}

    /// Compression type, see [buildkit compression
    /// docs](https://docs.docker.com/build/exporters/#compression)
    pub fn compression(mut self, compression: &ImageBuildOutputCompression) -> Self { unreachable!() 


}

    /// Compression level, see [buildkit compression
    /// docs](https://docs.docker.com/build/exporters/#compression)
    pub fn compression_level(mut self, compression_level: u8) -> Self { unreachable!() 


}

    /// Forcefully apply compression, see [buildkit compression
    /// docs](https://docs.docker.com/build/exporters/#compression)
    pub fn force_compression(mut self, force_compression: bool) -> Self { unreachable!() 


}

    /// Use OCI media types in exporter manifests. Defaults to `true` for `type=oci`, and `false`
    /// for `type=docker`. See [buildkit OCI media types
    /// docs](https://docs.docker.com/build/exporters/#oci-media-types)
    pub fn oci_mediatypes(mut self, oci_mediatypes: bool) -> Self { unreachable!() 


}

    /// Unpack image after creation (for use with containerd)
    pub fn unpack(mut self, unpack: bool) -> Self { unreachable!() 


}

    /// Store the result images to the worker's (for example, containerd) image store, and ensures
    /// that the image has all blobs in the content store. Ignored if the worker doesn't have image
    /// store (when using OCI workers, for example).
    pub fn store(mut self, store: bool) -> Self { unreachable!() 


}

    /// Attach an annotation with the respective `key` and `value` to the built image, see
    /// [buildkit annotations
    /// docs](https://docs.docker.com/build/exporters/oci-docker/#annotations)
    pub fn annotation(mut self, key: &str, value: &str) -> Self { unreachable!() 




}

    /// Consume this Builder instance to create an [`ImageRegistryOutput`] instance
    pub fn consume(self) -> ImageRegistryOutput { unreachable!() 

}
}
