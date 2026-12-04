# Install Theo Manager on an iPhone or iPad

Theo Manager is not in the App Store: publishing there, or signing the app so iPhones accept it
directly, needs the paid Apple Developer Program. There are two ways to use it anyway.

## 1. The web app (recommended)

Works on any iPhone or iPad, updates by itself, needs nothing else.

1. Open the web app in **Safari**.
2. Tap **Share**, then **Add to Home Screen**.
3. Open Theo Manager from its icon on the Home Screen: it runs full screen, like an app, and
   works offline.

## 2. The iOS app, with AltStore or SideStore

Each release has a file `theo-manager_<version>_ios.ipa`. It carries only an ad-hoc signature, so
an iPhone does not install it by itself: [AltStore](https://altstore.io) or
[SideStore](https://sidestore.io) sign it again with **your own free Apple ID**.

1. Install AltStore or SideStore on the iPhone (follow their guide; AltStore needs a computer
   with AltServer once).
2. Download the `.ipa` of the latest release on the iPhone and open it with AltStore or
   SideStore, or use **+** in its **My Apps** tab.
3. On iOS 16 and later, turn on **Settings › Privacy & Security › Developer Mode** when asked.

Limits that Apple sets for free Apple IDs:

- The app must be **refreshed every 7 days** (AltStore and SideStore do it in the background,
  or with **Refresh All**). If it expires, it does not open until refreshed; its data stays.
- At most **3** such apps on one device.

Your congregation's data is encrypted on the device either way. The way you install the app
does not change that.
