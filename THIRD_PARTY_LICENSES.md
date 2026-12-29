# Licenses and attribution

Marzuki licenses the original application source, original vector art and documentation under the [MIT License](LICENSE). Each third-party component retains its own terms. The MIT grant does not cover Google products, trademarks or dependencies.

| Component | Terms and provenance |
| --- | --- |
| [Manrope](https://github.com/googlefonts/manrope) | [SIL Open Font License 1.1](app/src/main/assets/MANROPE.txt). The app uses static 520 and 730 instances of the variable font. |
| [Lucide](https://github.com/lucide-icons/lucide/tree/89204a69c8cfa63369fdf300cd89540144ec69be) | [ISC and upstream MIT](app/src/main/assets/LUCIDE.txt). Selected SVG paths were converted for Android. |
| Rust dependencies | See the [package inventory and license texts](app/src/main/assets/NOTICES.txt) and [locked versions](Cargo.lock). The bundled [SQLite](https://sqlite.org/copyright.html) engine is public domain. |
| AndroidX, Kotlin and support libraries | [Runtime dependency lock](app/gradle.lockfile) and [Apache 2.0](https://www.apache.org/licenses/LICENSE-2.0). Test libraries do not ship in the app. |
| Google Play services | Supplied through Google's Maven repository under [Google SDK terms](https://developer.android.com/studio/terms). The app requires these proprietary services for authorization. Their dependency notices are included in NOTICES.txt. |
| Gradle wrapper 8.11.1 | [Gradle license](https://github.com/gradle/gradle/blob/v8.11.1/LICENSE) and [Apache 2.0](https://www.apache.org/licenses/LICENSE-2.0). |
| Mountain background | Generated with OpenAI ImageGen for this project. Reuse is permitted under the project license to the extent the author holds rights. No exclusivity is asserted. |

Open Settings → Privacy & about → Open-source notices in the app. To regenerate the inventory after dependency changes, first resolve the release classpath locally. Run `python3 scripts/notices.py`, then `python3 scripts/play-notices.py` once. Check changes against package licenses before distributing another build. Preserve these notices with redistributed copies.
