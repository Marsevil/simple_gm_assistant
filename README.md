# Description

The project was a poc to discover Freya UI framework. The goal is to provide an app for RPG game masters who don't want to replace pen and paper but are bored of writing down temporary information especially during fight.

- Initiative tracker.
- Turn counter.
- Status
- HP

# Dependencies

- Android sdk > 36 (for android build).

# Build

Project uses `cargo-make`, if not installed, you can find commends in use in `Makefile.toml`.

**Builded APKs** can be found in `AndroidApp/app/build/outputs/apk/<release|debug>/app-<release|debug>.apk`.

## Desktop

- `cargo run`

## Android

- `cargo make apk-build-install-<rel | dbg>` package the apk and install on the default device using `adb`.

The build system use `ANDROID_HOME` and `ANDROID_JAR` environment variables to find your android sdk installation and `.jar` file.

**Examples**

- `ANDROID_JAR=$ANDROID_HOME/platforms/android-35/android.jar cargo make apk-build-install-dbg`

# Features

1. Entity tracking.
  1. Allow the user to add entities using a label.
  2. Allow the user to delete an entity.
  3. Allow the user to rename an entity.
  4. Allow the user to choose if an entity is a player or a NPC.
  5. Allow the user to choose if an entity is an ally or an enemy.
2. Tracking turns
3. Initiative tracker
  1. Add entities with a label and an initiative score.
  2. Sort entities using their initiative score.
  3. Provide a way of custom sort for user constraint.
4. Tracking health point
  1. Initialize entity health point on creation.
  2. Allow the user to edit health point.
5. Tracking status
  1. Allow the user to add status on an entity by specifying a label and number of turn.
  2. Decrease remaining turn when turns advance.
  3. Decrease turn number should re-increase remaining turns for the status.

## 3.2 Sorting entities

Sorting entities must not change order of entities with same initiative. This ensure

## 4.2 Editing health point

Health point need to be settable as value but also calculated from the previous value. As an example, for an entity that got 10 HP, entering the value -3 set the value to 7.
