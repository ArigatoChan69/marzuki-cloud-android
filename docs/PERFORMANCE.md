# Performance · 0.1.0-alpha.1

## Distributed APK

![Signed package size by component](../assets/diagrams/apk-size.svg)

The chart groups stored ZIP entry lengths by path. The native library includes Rust and bundled native dependencies. DEX is Android bytecode. Assets include the typefaces, artwork, notices and baseline profiles. Other covers resources, the manifest, signatures, alignment and ZIP overhead.

| Measurement | Result |
| --- | --- |
| ARM64 APK, R8 release, version code 2 | 4,744,390 bytes (4.52 MiB) |
| Installed application size | Not yet measured |
| Cold and warm startup on a physical phone | Not yet measured |
| Foreground and background RAM on a physical phone | Not yet measured |
| Idle CPU | Not yet measured |
| Frame times and jank | Not yet measured |
| Large file transfer over a real connection | Not yet measured |
| Thumbnail hit rate and eviction cost | Not yet measured |
| Battery consumption | Not yet measured |

The download figure is the signed file length measured with `stat -c %s`. Installation adds Android-managed storage. There are no measurements from a physical phone yet.

## Signed APK on the Android emulator

[Observed run](https://github.com/ArigatoChan69/marzuki-cloud-android/actions/runs/52648696783) · 30 December 2026 · Android 14 (API 34) · Pixel 6 profile at 900 × 1950 and 360 dpi · Google APIs x86-64 image with ARM64 translation and software graphics on a hosted Ubuntu runner. The test installed the published R8 ARM64 APK, version 0.1.0-alpha.1, with no account. Translation and shared host load affect every result. These figures do not predict native ARM phone performance.

| Welcome screen | Five Android TotalTime readings, ms | Median |
| --- | --- | ---: |
| Process cold | 2,905 · 2,502 · 2,263 · 2,227 · 2,574 | 2,502 ms |
| Warm | 1,395 · 1,572 · 1,224 · 1,445 · 1,462 | 1,445 ms |

The first launch after installation took 4,030 ms and is reported separately. The [test script](../scripts/capture.py) then alternated force-stop and launch with Back and relaunch. Android classified each launch as COLD or WARM in `am start -W`. TotalTime measures activity launch, not readiness to transfer files.

| Memory snapshot | Total PSS |
| --- | ---: |
| Welcome screen after the last warm start | 52,875 KiB |
| Five seconds after pressing the system Home button | 58,912 KiB |

PSS (proportional set size) counts private memory and a share of common memory. These single `dumpsys meminfo` readings include translation overhead. They do not measure sustained background use or establish a memory trend.

## Rust engine on Linux

Single observations on an x86-64 Linux build VM, Rust 1.99.0 release profile, one test thread, synthetic inputs. Android and Google were outside this test.

| Task | Elapsed |
| --- | ---: |
| Stream and hash 128 MiB | 363.42 ms |
| Insert 1,000 synthetic records, replay discovery and render the first Activity page | 26.27 ms |

```sh
cargo test --release --locked -- --nocapture --test-threads=1
```

Rust handles the file stream in bounded chunks, so it can process a large file without storing the whole file in memory. The queue reads for hashing and reads again for upload. Resuming can require rehashing. Each transfer competes for device storage bandwidth. The loopback recovery test exercises interruption and resumption. It cannot predict cellular throughput.

Java provides Android file handles, authorization, jobs and drawing through JNI. The thumbnail cache is limited to 12 MiB or 4 MiB in the reduced memory mode. Decoding, drawing and other allocations can increase total memory beyond that limit.

## Device protocol for contributors

1. Record model, Android version, refresh rate, ABI, battery level, network, app version and build type. Use the same test files for every run and a dedicated account. Measure installed app, data and cache separately in Android Settings → Apps → Marzuki Cloud → Storage.
2. For a process-cold launch, force-stop the app before `adb shell am start -W -n win.marzuki.cloud/.Main`. Record TotalTime. For a warm start, finish the activity, confirm the process ID survives and relaunch. Separate hot resumes. Report median and range for at least five runs of each.
3. Sample `adb shell dumpsys meminfo win.marzuki.cloud` for total PSS after one minute on Home and five minutes after pressing Home on the phone. Record process death separately. Sample idle CPU with Android Studio Profiler for 60 seconds and disclose profiler overhead.
4. Reset `adb shell dumpsys gfxinfo win.marzuki.cloud reset`. Scroll the same grid twice. Collect `adb shell dumpsys gfxinfo win.marzuki.cloud framestats`. Compare frame percentiles and missed deadlines at the device refresh rate. Inspect cache misses on both passes with local instrumentation.
5. Upload a generated 1 GiB file on Wi-Fi. Interrupt and resume once. Compare final byte count and checksum. Record elapsed time, retries and peak PSS. Compare battery use with an idle control of equal duration and brightness in Android Battery usage. Repeat before drawing conclusions.

[Device helper](../scripts/device-check.sh) · [Android rendering guidance](https://developer.android.com/topic/performance/vitals/render)
