export NDK=${ANDROID_NDK_HOME:-$ANDROID_HOME/android-ndk-r27d}
export PATH=$NDK/toolchains/llvm/prebuilt/linux-x86_64/bin:$ANDROID_HOME/build-tools/35.0.0:$ANDROID_HOME/platform-tools:$PATH
export CC_aarch64_linux_android=aarch64-linux-android29-clang AR_aarch64_linux_android=llvm-ar
export CARGO_TARGET_AARCH64_LINUX_ANDROID_LINKER=$CC_aarch64_linux_android
export CARGO_TARGET_AARCH64_LINUX_ANDROID_RUSTFLAGS="-C link-arg=-Wl,-z,max-page-size=16384"
export CARGO_TARGET_AARCH64_LINUX_ANDROID_RUSTFLAGS="$CARGO_TARGET_AARCH64_LINUX_ANDROID_RUSTFLAGS --remap-path-prefix=$HOME=/user --remap-path-prefix=$PWD=/project"
export CFLAGS_aarch64_linux_android="-ffile-prefix-map=$HOME=/user -ffile-prefix-map=$PWD=/project"
