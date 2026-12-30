# Design notes

![Marzuki Cloud banner](../assets/branding/hero.webp)

The cloud outline and upload arrow come from the [Android launcher drawable](../app/src/main/res/drawable/cloud.xml). The folder on the banner is an illustration. The [social card](../assets/branding/social-preview.png) uses a narrower crop for link previews.

<img src="../assets/branding/logo.png" width="144" alt="Ice cyan cloud with an ivory upload arrow on graphite">

| Element | Color | Role |
| --- | --- | --- |
| Graphite | `#20282E` | Stable base behind text |
| Ice cyan | `#91F5FC` | Progress and selected states |
| Ivory | `#FFF2DE` | Primary action and upload arrow |

The app uses Manrope with a dusk landscape, four navigation destinations and Android views. On Android 13 and newer, accelerated canvases can use the AGSL glass shader. Older devices and software canvases use a simpler surface. Keep essential information readable with transparency reduced and motion disabled. Test small screens, enlarged text and TalkBack before changing spacing.
