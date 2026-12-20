# Keep JNI bridge classes and native method names for Mathwright Android hosts.
-keep class org.mathwright.android.NativeBridge { *; }
-keep class org.mathwright.android.NativeFailure { *; }
-keepclasseswithmembernames,includedescriptorclasses class * {
    native <methods>;
}
