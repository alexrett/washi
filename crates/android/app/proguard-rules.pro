# R8 rules for the release build (see app/build.gradle.kts).
#
# libwashi.so calls the app's classes through JNI by name: methods on
# MainActivity (readClipboardText, shareFiles, ...), ClipboardImage fields,
# Credentials, Spelling, NativeBridge. R8 cannot see those calls, so the
# whole package keeps its names and members.
-keep class dev.malikov.washi.** { *; }

# GameActivity's C++ side (libgame-activity, built into libwashi.so) calls
# GameActivity and its input classes the same way.
-keep class com.google.androidgamesdk.** { *; }

# Native methods keep their names (also in the default rules; stated here
# because the JNI symbol names depend on them).
-keepclasseswithmembernames,includedescriptorclasses class * {
    native <methods>;
}
