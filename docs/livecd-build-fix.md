# LiveCD artifact fix
Run 51827010076 compiled both architectures but artifact upload failed. The pinned upstream livecd target emits build/liveimg.iso; normalize the artifact filename to livecd.iso before upload. This corrects the observed missing-file failure, not guest bootability. Revalidate both architectures and ISO boot metadata.
