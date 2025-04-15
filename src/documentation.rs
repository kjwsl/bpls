use std::collections::HashMap;
use std::sync::OnceLock;

/// Documentation for an Android.bp module or property
#[derive(Clone, Debug)]
pub struct Documentation {
    /// Short description (single line)
    pub short_desc: String,
    /// Detailed description (can be multi-line, markdown supported)
    pub detailed_desc: Option<String>,
    /// Example usage (markdown code blocks supported)
    pub example: Option<String>,
    /// Related properties or modules
    pub related: Vec<String>,
    /// Android version when this module/property was introduced
    pub since_version: Option<String>,
    /// Compatibility information - which module types this property works with
    pub compatibility: Option<String>,
}

impl Documentation {
    /// Create a new Documentation with short description
    pub fn new(short_desc: &str) -> Self {
        Self {
            short_desc: short_desc.to_string(),
            detailed_desc: None,
            example: None,
            related: Vec::new(),
            since_version: None,
            compatibility: None,
        }
    }

    /// Add detailed description
    pub fn with_details(mut self, detailed_desc: &str) -> Self {
        self.detailed_desc = Some(detailed_desc.to_string());
        self
    }

    /// Add example
    pub fn with_example(mut self, example: &str) -> Self {
        self.example = Some(example.to_string());
        self
    }

    /// Add related items
    pub fn with_related(mut self, related: Vec<&str>) -> Self {
        self.related = related.into_iter().map(|s| s.to_string()).collect();
        self
    }
    
    /// Add version information
    pub fn with_version(mut self, version: &str) -> Self {
        self.since_version = Some(version.to_string());
        self
    }
    
    /// Add compatibility information
    pub fn with_compatibility(mut self, compatibility: &str) -> Self {
        self.compatibility = Some(compatibility.to_string());
        self
    }
}

/// Repository of module documentation
static MODULE_DOCS: OnceLock<HashMap<String, Documentation>> = OnceLock::new();

/// Repository of property documentation
static PROPERTY_DOCS: OnceLock<HashMap<String, Documentation>> = OnceLock::new();

/// Get documentation for a module
pub fn get_module_doc(module_name: &str) -> Option<&Documentation> {
    MODULE_DOCS.get_or_init(init_module_docs).get(module_name)
}

/// Get documentation for a property
pub fn get_property_doc(property_name: &str) -> Option<&Documentation> {
    PROPERTY_DOCS.get_or_init(init_property_docs).get(property_name)
}

/// Initialize module documentation
fn init_module_docs() -> HashMap<String, Documentation> {
    let mut docs = HashMap::new();
    
    // cc_binary
    docs.insert(
        "cc_binary".to_string(),
        Documentation::new("Builds a C++ binary that can be executed on a device")
            .with_details(
                "A cc_binary module compiles sources into an executable binary for the target device.\n\
                \n\
                Binaries are installed into `/system/bin/` by default, unless the `vendor` \
                property is set to true, in which case they're installed into `/vendor/bin/`."
            )
            .with_example(
                "```\ncc_binary {\n    name: \"example_binary\",\n    srcs: [\"main.cpp\"],\n    shared_libs: [\"liblog\"],\n}\n```"
            )
            .with_related(vec!["cc_library", "cc_library_shared", "cc_library_static"])
            .with_version("1.0")
            .with_compatibility("cc_library, cc_library_shared, cc_library_static")
    );
    
    // cc_library_shared
    docs.insert(
        "cc_library_shared".to_string(),
        Documentation::new("Builds a shared C++ library (*.so file)")
            .with_details(
                "A cc_library_shared module compiles sources into a shared library (*.so) for the target device.\n\
                \n\
                Shared libraries are installed into `/system/lib/` or `/system/lib64/` by default, \
                unless the `vendor` property is set to true, in which case they're installed into \
                `/vendor/lib/` or `/vendor/lib64/` respectively."
            )
            .with_example(
                "```\ncc_library_shared {\n    name: \"libexample\",\n    srcs: [\"lib.cpp\"],\n    export_include_dirs: [\"include\"],\n}\n```"
            )
            .with_related(vec!["cc_library", "cc_binary", "cc_library_static"])
            .with_version("1.0")
            .with_compatibility("cc_library, cc_binary, cc_library_static")
    );
    
    // cc_library_static
    docs.insert(
        "cc_library_static".to_string(),
        Documentation::new("Builds a static C++ library (*.a file)")
            .with_details(
                "A cc_library_static module compiles sources into a static library (*.a) for the target device.\n\
                \n\
                Static libraries are not installed onto the device. Instead, they're linked into other modules \
                that depend on them."
            )
            .with_example(
                "```\ncc_library_static {\n    name: \"libexample_static\",\n    srcs: [\"lib.cpp\"],\n    export_include_dirs: [\"include\"],\n}\n```"
            )
            .with_related(vec!["cc_library", "cc_library_shared", "whole_static_libs"])
            .with_version("1.0")
            .with_compatibility("cc_library, cc_library_shared, whole_static_libs")
    );
    
    // cc_library
    docs.insert(
        "cc_library".to_string(),
        Documentation::new("Builds both shared and static C++ libraries")
            .with_details(
                "A cc_library module creates both cc_library_shared and cc_library_static modules with the \
                same name. This is a convenient way to build both shared and static versions of the same library."
            )
            .with_related(vec!["cc_library_shared", "cc_library_static"])
            .with_version("1.0")
            .with_compatibility("cc_library_shared, cc_library_static")
    );
    
    // android_app
    docs.insert(
        "android_app".to_string(),
        Documentation::new("Builds an Android application package (APK)")
            .with_details(
                "An android_app module creates an Android application package, including processing resources, \
                building Java sources, and packaging everything into an APK file."
            )
            .with_example(
                "```\nandroid_app {\n    name: \"ExampleApp\",\n    srcs: [\"src/**/*.java\"],\n    resource_dirs: [\"res\"],\n    sdk_version: \"current\",\n}\n```"
            )
            .with_related(vec!["java_library", "android_library"])
            .with_version("1.0")
            .with_compatibility("java_library, android_library")
    );
    
    // java_library
    docs.insert(
        "java_library".to_string(),
        Documentation::new("Builds a Java library (*.jar file)")
            .with_details(
                "A java_library module compiles Java sources into a JAR file that can be used by other Java modules."
            )
            .with_example(
                "```\njava_library {\n    name: \"example-lib\",\n    srcs: [\"src/**/*.java\"],\n    sdk_version: \"current\",\n}\n```"
            )
            .with_related(vec!["android_library", "java_library_static"])
            .with_version("1.0")
            .with_compatibility("android_library, java_library_static")
    );
    
    // prebuilt_etc
    docs.insert(
        "prebuilt_etc".to_string(),
        Documentation::new("Installs a prebuilt file to system/etc directory")
            .with_details(
                "A prebuilt_etc module installs an existing file to the `/system/etc/` directory, or \
                `/vendor/etc/` if the `vendor` property is set to true."
            )
            .with_example(
                "```\nprebuilt_etc {\n    name: \"example_conf\",\n    src: \"example.conf\",\n    sub_dir: \"config\",\n}\n```"
            )
            .with_version("1.0")
            .with_compatibility("cc_library")
    );
    
    // Additional module types

    // android_library
    docs.insert(
        "android_library".to_string(),
        Documentation::new("Builds an Android library (.aar file)")
            .with_details(
                "An android_library module compiles Java sources and Android resources into an AAR file. \
                Libraries can include their own resources and custom views that can be reused across \
                multiple applications."
            )
            .with_example(
                "```\nandroid_library {\n    name: \"example-lib\",\n    srcs: [\"src/**/*.java\"],\n    resource_dirs: [\"res\"],\n    sdk_version: \"current\",\n}\n```"
            )
            .with_related(vec!["java_library", "android_app"])
            .with_version("1.0")
            .with_compatibility("java_library, android_app")
    );
    
    // cc_test
    docs.insert(
        "cc_test".to_string(),
        Documentation::new("Builds a C/C++ test binary")
            .with_details(
                "A cc_test module compiles C/C++ sources into a test binary. Tests are run automatically \
                during the build process, and test failures will cause the build to fail.\n\
                \n\
                These tests use the Google Test framework by default."
            )
            .with_example(
                "```\ncc_test {\n    name: \"example_test\",\n    srcs: [\"test.cpp\"],\n    shared_libs: [\"libexample\"],\n}\n```"
            )
            .with_related(vec!["cc_binary", "cc_library"])
            .with_version("1.0")
            .with_compatibility("cc_binary, cc_library")
    );
    
    // cc_defaults
    docs.insert(
        "cc_defaults".to_string(),
        Documentation::new("Defines default values for C/C++ module properties")
            .with_details(
                "A cc_defaults module defines a set of property values that can be inherited by other \
                modules using the `defaults` property. This is useful for sharing common configurations \
                across multiple modules."
            )
            .with_example(
                "```\ncc_defaults {\n    name: \"example_defaults\",\n    cflags: [\"-Wall\", \"-Werror\"],\n    shared_libs: [\"liblog\"],\n}\n\ncc_binary {\n    name: \"example\",\n    defaults: [\"example_defaults\"],\n    srcs: [\"main.cpp\"],\n}\n```"
            )
            .with_related(vec!["cc_binary", "cc_library", "defaults"])
            .with_version("1.0")
            .with_compatibility("cc_binary, cc_library, defaults")
    );
    
    // filegroup
    docs.insert(
        "filegroup".to_string(),
        Documentation::new("Groups files for use by other modules")
            .with_details(
                "A filegroup module groups files together so they can be referenced by other modules. \
                This is useful for sharing common source files between multiple modules."
            )
            .with_example(
                "```\nfilegroup {\n    name: \"common_srcs\",\n    srcs: [\"common/*.cpp\"],\n}\n\ncc_library {\n    name: \"libexample\",\n    srcs: [\":common_srcs\", \"specific.cpp\"],\n}\n```"
            )
            .with_version("1.0")
            .with_compatibility("cc_library")
    );
    
    // apex
    docs.insert(
        "apex".to_string(),
        Documentation::new("Builds an Android Pony EXpress (APEX) package")
            .with_details(
                "An apex module builds an APEX package. APEX is a package format for system components, \
                allowing them to be updated independently of the Android system image.\n\
                \n\
                APEX packages contain executables, shared libraries, and configuration files."
            )
            .with_example(
                "```\napex {\n    name: \"com.example.apex\",\n    manifest: \"apex_manifest.json\",\n    key: \"apex.key\",\n    native_shared_libs: [\"libexample\"],\n    binaries: [\"example_binary\"],\n}\n```"
            )
            .with_version("1.0")
            .with_compatibility("cc_binary")
    );
    
    // android_app_certificate
    docs.insert(
        "android_app_certificate".to_string(),
        Documentation::new("Defines a certificate for signing Android apps")
            .with_details(
                "An android_app_certificate module defines a certificate that can be used to sign Android \
                application packages (APKs). This is referenced by the `certificate` property of android_app modules."
            )
            .with_example(
                "```\nandroid_app_certificate {\n    name: \"example_cert\",\n    certificate: \"example\",  // refers to example.x509.pem and example.pk8 files\n}\n```"
            )
            .with_related(vec!["android_app", "certificate"])
            .with_version("1.0")
            .with_compatibility("android_app, certificate")
    );
    
    // sh_binary
    docs.insert(
        "sh_binary".to_string(),
        Documentation::new("Installs a shell script as an executable")
            .with_details(
                "A sh_binary module installs a shell script into `/system/bin/` \
                or `/vendor/bin/` if the `vendor` property is true. The script is made executable."
            )
            .with_example(
                "```\nsh_binary {\n    name: \"example_script\",\n    src: \"example.sh\",\n    vendor: true,\n}\n```"
            )
            .with_version("1.0")
            .with_compatibility("cc_library")
    );
    
    // cc_genrule
    docs.insert(
        "cc_genrule".to_string(),
        Documentation::new("Generates source files using a shell command during the build")
            .with_details(
                "A cc_genrule module runs a shell command during the build process to generate \
                source files. This is similar to a regular genrule, but adds C/C++-specific variables \
                like $(CC) and $(CXX)."
            )
            .with_example(
                "```\ncc_genrule {\n    name: \"generated_headers\",\n    cmd: \"$(CC) -E $(in) > $(out)\",\n    srcs: [\"input.h.in\"],\n    out: [\"generated.h\"],\n}\n```"
            )
            .with_related(vec!["genrule"])
            .with_version("1.0")
            .with_compatibility("cc_genrule")
    );
    
    // genrule
    docs.insert(
        "genrule".to_string(),
        Documentation::new("Generates files using a shell command during the build")
            .with_details(
                "A genrule module runs a shell command during the build process to generate files. \
                These generated files can then be used by other modules."
            )
            .with_example(
                "```\ngenrule {\n    name: \"generated_config\",\n    cmd: \"sed -e 's/@VERSION@/1.0/' $(in) > $(out)\",\n    srcs: [\"config.template\"],\n    out: [\"config.xml\"],\n}\n```"
            )
            .with_related(vec!["cc_genrule", "filegroup"])
            .with_version("1.0")
            .with_compatibility("genrule")
    );
    
    // java_test
    docs.insert(
        "java_test".to_string(),
        Documentation::new("Builds a Java test")
            .with_details(
                "A java_test module compiles Java source files into a test package that can be run \
                on an Android device or host. It typically uses JUnit as the test framework."
            )
            .with_example(
                "```\njava_test {\n    name: \"example-tests\",\n    srcs: [\"src/**/*.java\"],\n    static_libs: [\"junit\"],\n    sdk_version: \"current\",\n}\n```"
            )
            .with_related(vec!["java_library", "cc_test"])
            .with_version("1.0")
            .with_compatibility("java_library, cc_test")
    );
    
    // java_defaults
    docs.insert(
        "java_defaults".to_string(),
        Documentation::new("Defines default values for Java module properties")
            .with_details(
                "A java_defaults module defines a set of property values that can be inherited \
                by other Java modules using the `defaults` property. This reduces duplication across modules."
            )
            .with_example(
                "```\njava_defaults {\n    name: \"example-defaults\",\n    sdk_version: \"current\",\n    srcs: [\"common/**/*.java\"],\n}\n\njava_library {\n    name: \"example-lib\",\n    defaults: [\"example-defaults\"],\n    srcs: [\"specific/**/*.java\"],\n}\n```"
            )
            .with_related(vec!["java_library", "cc_defaults", "defaults"])
            .with_version("1.0")
            .with_compatibility("java_library, cc_defaults, defaults")
    );
    
    // soong_namespace
    docs.insert(
        "soong_namespace".to_string(),
        Documentation::new("Defines a Soong namespace for module visibility")
            .with_details(
                "A soong_namespace declaration creates a new namespace for modules within the directory \
                and its subdirectories. This controls module visibility across directories and enables \
                better isolation between different parts of the codebase."
            )
            .with_example(
                "```\nsoong_namespace {\n    imports: [\n        \"path/to/other/namespace\",\n    ],\n}\n```"
            )
            .with_version("1.0")
            .with_compatibility("soong_namespace")
    );
    
    // java_library_static
    docs.insert(
        "java_library_static".to_string(),
        Documentation::new("Builds a static Java library")
            .with_details(
                "A java_library_static module compiles Java sources into a JAR file that is not installed on the \
                device but can be statically included in other Java modules."
            )
            .with_example(
                "```\njava_library_static {\n    name: \"example-static-lib\",\n    srcs: [\"src/**/*.java\"],\n    sdk_version: \"current\",\n}\n```"
            )
            .with_related(vec!["java_library", "cc_library_static"])
            .with_version("1.0")
            .with_compatibility("java_library, cc_library_static")
    );
    
    // python_binary_host
    docs.insert(
        "python_binary_host".to_string(),
        Documentation::new("Builds a Python binary for use on the host during build")
            .with_details(
                "A python_binary_host module packages Python scripts into an executable \
                that can be run on the build host. This is useful for build-time tools written in Python."
            )
            .with_example(
                "```\npython_binary_host {\n    name: \"example_tool\",\n    main: \"main.py\",\n    srcs: [\"*.py\"],\n}\n```"
            )
            .with_related(vec!["python_library_host"])
            .with_version("1.0")
            .with_compatibility("python_binary_host")
    );
    
    // python_library_host
    docs.insert(
        "python_library_host".to_string(),
        Documentation::new("Builds a Python library for use on the host during build")
            .with_details(
                "A python_library_host module packages Python scripts into a library \
                that can be imported by other Python modules on the build host."
            )
            .with_example(
                "```\npython_library_host {\n    name: \"example_lib\",\n    srcs: [\"*.py\"],\n}\n```"
            )
            .with_related(vec!["python_binary_host"])
            .with_version("1.0")
            .with_compatibility("python_binary_host")
    );
    
    // android_test
    docs.insert(
        "android_test".to_string(),
        Documentation::new("Builds an Android test application (APK)")
            .with_details(
                "An android_test module creates an Android test application package, \
                including processing resources, building Java sources, and packaging everything into an APK file. \
                Used for instrumenting other Android applications."
            )
            .with_example(
                "```\nandroid_test {\n    name: \"ExampleTest\",\n    srcs: [\"src/**/*.java\"],\n    static_libs: [\"junit\", \"androidx.test.rules\"],\n    certificate: \"platform\",\n    sdk_version: \"current\",\n}\n```"
            )
            .with_related(vec!["android_app", "java_test"])
            .with_version("1.0")
            .with_compatibility("android_app, java_test")
    );
    
    // bazel_module
    docs.insert(
        "bazel_module".to_string(),
        Documentation::new("Defines a Bazel module used for mixed builds")
            .with_details(
                "A bazel_module declaration specifies a Bazel module for use in mixed builds \
                where both Soong and Bazel are used. This allows for gradual migration between build systems."
            )
            .with_example(
                "```\nbazel_module {\n    name: \"example_module\",\n    bp2build_available: true,\n}\n```"
            )
            .with_version("1.0")
            .with_compatibility("bazel_module")
    );
    
    // Rust modules
    docs.insert(
        "rust_binary".to_string(),
        Documentation::new("Builds a Rust binary")
            .with_details(
                "A rust_binary module compiles Rust source files into a binary executable."
            )
            .with_example(
                "```\nrust_binary {\n    name: \"example_binary\",\n    srcs: [\"src/main.rs\"],\n    rustlibs: [\"libexample\"],\n}\n```"
            )
            .with_version("1.0")
            .with_compatibility("rust_binary")
    );
    
    docs.insert(
        "rust_library".to_string(),
        Documentation::new("Builds a Rust library for device")
            .with_details(
                "A rust_library module compiles Rust source files into a static or shared library for use on device."
            )
            .with_example(
                "```\nrust_library {\n    name: \"libexample\",\n    crate_name: \"example\",\n    srcs: [\"src/lib.rs\"],\n}\n```"
            )
            .with_version("1.0")
            .with_compatibility("rust_library")
    );
    
    docs.insert(
        "rust_library_host".to_string(),
        Documentation::new("Builds a Rust library for host")
            .with_details(
                "A rust_library_host module compiles Rust source files into a library for use on the host."
            )
            .with_example(
                "```\nrust_library_host {\n    name: \"libexample\",\n    crate_name: \"example\",\n    srcs: [\"src/lib.rs\"],\n}\n```"
            )
            .with_version("1.0")
            .with_compatibility("rust_library_host")
    );
    
    docs.insert(
        "rust_test".to_string(),
        Documentation::new("Builds a Rust test")
            .with_details(
                "A rust_test module compiles a Rust test suite and packages it as a test binary."
            )
            .with_example(
                "```\nrust_test {\n    name: \"example_test\",\n    srcs: [\"src/test.rs\"],\n    rustlibs: [\"libexample\"],\n}\n```"
            )
            .with_version("1.0")
            .with_compatibility("rust_test")
    );
    
    docs.insert(
        "cc_rust_test".to_string(),
        Documentation::new("Builds a Rust and C/C++ integration test")
            .with_details(
                "A cc_rust_test module compiles a test that combines Rust and C/C++ code."
            )
            .with_example(
                "```\ncc_rust_test {\n    name: \"example_test\",\n    srcs: [\"src/test.rs\", \"src/native.cpp\"],\n    rustlibs: [\"libexample\"],\n}\n```"
            )
            .with_version("1.0")
            .with_compatibility("cc_rust_test")
    );
    
    docs.insert(
        "cc_prebuilt_binary".to_string(),
        Documentation::new("Prebuilt C/C++ binary")
            .with_details(
                "A cc_prebuilt_binary module is a precompiled C/C++ binary without source."
            )
            .with_example(
                "```\ncc_prebuilt_binary {\n    name: \"example_binary\",\n    srcs: [\"prebuilt/example_binary\"],\n}\n```"
            )
            .with_version("1.0")
            .with_compatibility("cc_prebuilt_binary")
    );
    
    docs.insert(
        "cc_prebuilt_library".to_string(),
        Documentation::new("Prebuilt C/C++ library")
            .with_details(
                "A cc_prebuilt_library module is a precompiled C/C++ library without source."
            )
            .with_example(
                "```\ncc_prebuilt_library {\n    name: \"libexample\",\n    srcs: [\"prebuilt/libexample.so\"],\n}\n```"
            )
            .with_version("1.0")
            .with_compatibility("cc_prebuilt_library")
    );
    
    docs.insert(
        "cc_prebuilt_library_shared".to_string(),
        Documentation::new("Prebuilt C/C++ shared library")
            .with_details(
                "A cc_prebuilt_library_shared module is a precompiled C/C++ shared library without source."
            )
            .with_example(
                "```\ncc_prebuilt_library_shared {\n    name: \"libexample\",\n    srcs: [\"prebuilt/libexample.so\"],\n}\n```"
            )
            .with_version("1.0")
            .with_compatibility("cc_prebuilt_library_shared")
    );
    
    docs.insert(
        "cc_prebuilt_library_static".to_string(),
        Documentation::new("Prebuilt C/C++ static library")
            .with_details(
                "A cc_prebuilt_library_static module is a precompiled C/C++ static library without source."
            )
            .with_example(
                "```\ncc_prebuilt_library_static {\n    name: \"libexample\",\n    srcs: [\"prebuilt/libexample.a\"],\n}\n```"
            )
            .with_version("1.0")
            .with_compatibility("cc_prebuilt_library_static")
    );
    
    docs.insert(
        "java_binary".to_string(),
        Documentation::new("Builds a Java binary")
            .with_details(
                "A java_binary module compiles Java source files into a binary JAR file with a main class."
            )
            .with_example(
                "```\njava_binary {\n    name: \"example\",\n    srcs: [\"src/**/*.java\"],\n    main_class: \"com.example.Main\",\n}\n```"
            )
            .with_version("1.0")
            .with_compatibility("java_binary")
    );
    
    docs.insert(
        "java_genrule".to_string(),
        Documentation::new("Generates Java source with a command")
            .with_details(
                "A java_genrule module runs a command to generate Java source files."
            )
            .with_example(
                "```\njava_genrule {\n    name: \"example_gen\",\n    tools: [\"tool_binary\"],\n    cmd: \"$(location tool_binary) --input $(in) --output $(out)\",\n    srcs: [\"input.txt\"],\n    out: [\"Generated.java\"],\n}\n```"
            )
            .with_version("1.0")
            .with_compatibility("java_genrule")
    );
    
    docs.insert(
        "aidl_interface".to_string(),
        Documentation::new("Defines an AIDL interface")
            .with_details(
                "An aidl_interface module defines an AIDL interface and generates stubs, proxies, and headers."
            )
            .with_example(
                "```\naidl_interface {\n    name: \"example_interface\",\n    srcs: [\"IExample.aidl\"],\n    stability: \"vintf\",\n}\n```"
            )
            .with_version("1.0")
            .with_compatibility("aidl_interface")
    );
    
    docs.insert(
        "android_app_import".to_string(),
        Documentation::new("Imports a prebuilt APK")
            .with_details(
                "An android_app_import module imports a prebuilt APK."
            )
            .with_example(
                "```\nandroid_app_import {\n    name: \"example_app\",\n    apk: \"prebuilt/example.apk\",\n    certificate: \"platform\",\n}\n```"
            )
            .with_version("1.0")
            .with_compatibility("android_app_import")
    );
    
    docs.insert(
        "java_sdk_library".to_string(),
        Documentation::new("Builds an Android SDK library")
            .with_details(
                "A java_sdk_library module builds an Android SDK library with stubs for different SDK levels."
            )
            .with_example(
                "```\njava_sdk_library {\n    name: \"example-sdk\",\n    srcs: [\"src/**/*.java\"],\n    api_packages: [\"com.example\"],\n}\n```"
            )
            .with_version("1.0")
            .with_compatibility("java_sdk_library")
    );
    
    docs.insert(
        "android_test_helper_app".to_string(),
        Documentation::new("Builds a helper app for testing")
            .with_details(
                "An android_test_helper_app module builds an Android app used as a helper for testing."
            )
            .with_example(
                "```\nandroid_test_helper_app {\n    name: \"TestHelper\",\n    srcs: [\"src/**/*.java\"],\n    manifest: \"AndroidManifest.xml\",\n}\n```"
            )
            .with_version("1.0")
            .with_compatibility("android_test_helper_app")
    );
    
    docs.insert(
        "prebuilt_apex".to_string(),
        Documentation::new("Imports a prebuilt APEX package")
            .with_details(
                "A prebuilt_apex module imports a prebuilt APEX package."
            )
            .with_example(
                "```\nprebuilt_apex {\n    name: \"example.apex\",\n    src: \"prebuilt/example.apex\",\n}\n```"
            )
            .with_version("1.0")
            .with_compatibility("prebuilt_apex")
    );
    
    docs.insert(
        "cc_fuzz".to_string(),
        Documentation::new("Builds a C/C++ fuzzer test")
            .with_details(
                "A cc_fuzz module builds a C/C++ fuzzer test for finding bugs through fuzzing."
            )
            .with_example(
                "```\ncc_fuzz {\n    name: \"example_fuzzer\",\n    srcs: [\"example_fuzzer.cpp\"],\n    corpus: [\"corpus/*\"],\n}\n```"
            )
            .with_version("1.0")
            .with_compatibility("cc_fuzz")
    );
    
    docs.insert(
        "cc_benchmark".to_string(),
        Documentation::new("Builds a C/C++ benchmark")
            .with_details(
                "A cc_benchmark module builds a C/C++ benchmark using the Google Benchmark library."
            )
            .with_example(
                "```\ncc_benchmark {\n    name: \"example_benchmark\",\n    srcs: [\"example_benchmark.cpp\"],\n}\n```"
            )
            .with_version("1.0")
            .with_compatibility("cc_benchmark")
    );
    
    docs.insert(
        "hidl_interface".to_string(),
        Documentation::new("Defines a HIDL interface")
            .with_details(
                "A hidl_interface module defines a HIDL (Hardware Interface Definition Language) interface."
            )
            .with_example(
                "```\nhidl_interface {\n    name: \"android.hardware.example@1.0\",\n    root: \"android.hardware\",\n    srcs: [\"IExample.hal\"],\n}\n```"
            )
            .with_version("1.0")
            .with_compatibility("hidl_interface")
    );
    
    docs.insert(
        "src".to_string(),
        Documentation::new("Source file for this module")
            .with_details(
                "The source file to be used for this module. This is typically used for prebuilt modules \
                where only a single source file is needed, rather than a list.\n\
                \n\
                The source file path is relative to the Android.bp file's directory."
            )
            .with_example(
                "```\nsrc: \"prebuilt/example.so\",\n```"
            )
            .with_version("1.0")
            .with_compatibility("prebuilt_etc, cc_prebuilt_binary, cc_prebuilt_library, cc_prebuilt_library_shared, cc_prebuilt_library_static, prebuilt_apex, android_app_import")
    );
    
    docs
}

/// Initialize property documentation
fn init_property_docs() -> HashMap<String, Documentation> {
    let mut docs = HashMap::new();
    
    // name
    docs.insert(
        "name".to_string(),
        Documentation::new("Unique name for this module")
            .with_details(
                "The name is used to reference this module from other modules. It must be unique \
                across all Android.bp files in the Android source tree.\n\
                \n\
                For cc_library_* modules, the name is also used as the name of the library file. \
                For example, `libexample.so` for a shared library named \"example\"."
            )
            .with_version("1.0")
            .with_compatibility("*")
    );
    
    // srcs
    docs.insert(
        "srcs".to_string(),
        Documentation::new("Source files for this module")
            .with_details(
                "List of source files to be compiled. Can include wildcards for matching multiple files.\n\
                \n\
                Source files are relative to the Android.bp file's directory."
            )
            .with_example(
                "```\nsrcs: [\n    \"*.cpp\",\n    \"core/*.cpp\",\n],\n```"
            )
            .with_version("1.0")
            .with_compatibility("cc_library_shared, cc_library_static, cc_library, android_app, java_library, android_library, cc_test, cc_defaults, filegroup, apex, android_app_certificate, sh_binary, cc_genrule, genrule, java_test, java_defaults, soong_namespace, java_library_static, python_binary_host, python_library_host, android_test, bazel_module, rust_binary, rust_library, rust_library_host, rust_test, cc_rust_test, cc_benchmark, cc_fuzz, java_binary, hidl_interface, aidl_interface")
    );
    
    // vendor
    docs.insert(
        "vendor".to_string(),
        Documentation::new("Boolean flag to indicate if this module should be installed to the vendor partition")
            .with_details(
                "When set to true, the module is built for the vendor partition instead of the system partition.\n\
                \n\
                For libraries and binaries, this changes the installation directory to `/vendor/lib/`, \
                `/vendor/lib64/`, or `/vendor/bin/` as appropriate."
            )
            .with_example(
                "```\nvendor: true,\n```"
            )
            .with_version("1.0")
            .with_compatibility("cc_library_shared, cc_library_static, cc_library, android_app, java_library, android_library, cc_test, cc_defaults, filegroup, apex, android_app_certificate, sh_binary, cc_genrule, genrule, java_test, java_defaults, soong_namespace, java_library_static, python_binary_host, python_library_host, android_test, bazel_module")
    );
    
    // shared_libs
    docs.insert(
        "shared_libs".to_string(),
        Documentation::new("List of shared libraries to link against")
            .with_details(
                "These libraries will be included in the runtime dependencies.\n\
                \n\
                The listed libraries will be linked at build time and added to the DT_NEEDED list \
                in the built module."
            )
            .with_example(
                "```\nshared_libs: [\n    \"liblog\",\n    \"libutils\",\n],\n```"
            )
            .with_related(vec!["static_libs", "whole_static_libs"])
            .with_version("1.0")
            .with_compatibility("cc_library_shared, cc_library_static, cc_library, android_app, java_library, android_library, cc_test, cc_defaults, filegroup, apex, android_app_certificate, sh_binary, cc_genrule, genrule, java_test, java_defaults, soong_namespace, java_library_static, python_binary_host, python_library_host, android_test, bazel_module")
    );
    
    // static_libs
    docs.insert(
        "static_libs".to_string(),
        Documentation::new("List of static libraries to link against")
            .with_details(
                "These libraries will be statically linked into the binary.\n\
                \n\
                Only the object files from the static library that resolve undefined symbols \
                will be included in the final binary."
            )
            .with_example(
                "```\nstatic_libs: [\n    \"libbase\",\n    \"libjsoncpp\",\n],\n```"
            )
            .with_related(vec!["shared_libs", "whole_static_libs"])
            .with_version("1.0")
            .with_compatibility("cc_library_shared, cc_library_static, cc_library, android_app, java_library, android_library, cc_test, cc_defaults, filegroup, apex, android_app_certificate, sh_binary, cc_genrule, genrule, java_test, java_defaults, soong_namespace, java_library_static, python_binary_host, python_library_host, android_test, bazel_module")
    );
    
    // cflags
    docs.insert(
        "cflags".to_string(),
        Documentation::new("Compiler flags for C/C++ files")
            .with_details(
                "Additional compilation flags to pass to the C/C++ compiler.\n\
                \n\
                These flags will be applied to all source files in the module."
            )
            .with_example(
                "```\ncflags: [\n    \"-Wall\",\n    \"-Werror\",\n    \"-DNDEBUG\",\n],\n```"
            )
            .with_related(vec!["cppflags", "local_include_dirs"])
            .with_version("1.0")
            .with_compatibility("cc_library_shared, cc_library_static, cc_library, android_app, java_library, android_library, cc_test, cc_defaults, filegroup, apex, android_app_certificate, sh_binary, cc_genrule, genrule, java_test, java_defaults, soong_namespace, java_library_static, python_binary_host, python_library_host, android_test, bazel_module")
    );
    
    // local_include_dirs
    docs.insert(
        "local_include_dirs".to_string(),
        Documentation::new("List of directories to include in the include path")
            .with_details(
                "These directories are local to the module and are not exported to other modules.\n\
                \n\
                The directories are relative to the directory containing the Android.bp file."
            )
            .with_example(
                "```\nlocal_include_dirs: [\n    \"include\",\n    \"src\",\n],\n```"
            )
            .with_related(vec!["include_dirs", "export_include_dirs"])
            .with_version("1.0")
            .with_compatibility("cc_library_shared, cc_library_static, cc_binary, cc_library, android_app, java_library, android_library, cc_test, cc_defaults, filegroup, apex, android_app_certificate, sh_binary, cc_genrule, genrule, java_test, java_defaults, soong_namespace, java_library_static, python_binary_host, python_library_host, android_test, bazel_module")
    );
    
    // export_include_dirs
    docs.insert(
        "export_include_dirs".to_string(),
        Documentation::new("List of directories to be exported as include paths")
            .with_details(
                "These directories are added to the include path of any module that depends on this module.\n\
                \n\
                The directories are relative to the directory containing the Android.bp file."
            )
            .with_example(
                "```\nexport_include_dirs: [\n    \"include\",\n],\n```"
            )
            .with_related(vec!["local_include_dirs", "include_dirs"])
            .with_version("1.0")
            .with_compatibility("cc_library_shared, cc_library_static, cc_library, android_app, java_library, android_library, cc_test, cc_defaults, filegroup, apex, android_app_certificate, sh_binary, cc_genrule, genrule, java_test, java_defaults, soong_namespace, java_library_static, python_binary_host, python_library_host, android_test, bazel_module")
    );
    
    // defaults
    docs.insert(
        "defaults".to_string(),
        Documentation::new("List of default modules to include the properties from")
            .with_details(
                "Properties from the default modules will be inherited by this module.\n\
                \n\
                This is useful to share common properties between multiple modules without repetition."
            )
            .with_example(
                "```\ndefaults: [\"common_defaults\"],\n```"
            )
            .with_version("1.0")
            .with_compatibility("cc_library_shared, cc_library_static, cc_library, android_app, java_library, android_library, cc_test, cc_defaults, filegroup, apex, android_app_certificate, sh_binary, cc_genrule, genrule, java_test, java_defaults, soong_namespace, java_library_static, python_binary_host, python_library_host, android_test, bazel_module")
    );
    
    // host_supported
    docs.insert(
        "host_supported".to_string(),
        Documentation::new("Boolean flag indicating if this module should be built for the host")
            .with_details(
                "When set to true, the module will also be built for the host platform.\n\
                \n\
                This allows using the module during the build process or for host-side tools."
            )
            .with_example(
                "```\nhost_supported: true,\n```"
            )
            .with_version("1.0")
            .with_compatibility("cc_library_shared, cc_library_static, cc_library, android_app, java_library, android_library, cc_test, cc_defaults, filegroup, apex, android_app_certificate, sh_binary, cc_genrule, genrule, java_test, java_defaults, soong_namespace, java_library_static, python_binary_host, python_library_host, android_test, bazel_module")
    );
    
    // device_supported
    docs.insert(
        "device_supported".to_string(),
        Documentation::new("Boolean flag indicating if this module should be built for the device")
            .with_details(
                "When set to false, the module will not be built for the device.\n\
                \n\
                This is useful for host-only modules when combined with `host_supported: true`."
            )
            .with_example(
                "```\ndevice_supported: false,\nhost_supported: true,\n```"
            )
            .with_version("1.0")
            .with_compatibility("cc_library_shared, cc_library_static, cc_library, android_app, java_library, android_library, cc_test, cc_defaults, filegroup, apex, android_app_certificate, sh_binary, cc_genrule, genrule, java_test, java_defaults, soong_namespace, java_library_static, python_binary_host, python_library_host, android_test, bazel_module")
    );
    
    // installable
    docs.insert(
        "installable".to_string(),
        Documentation::new("Boolean flag indicating if this module is installable")
            .with_details(
                "When set to false, the module will not be installed on the target.\n\
                \n\
                The module will still be built and can be used as a dependency by other modules."
            )
            .with_example(
                "```\ninstallable: false,\n```"
            )
            .with_version("1.0")
            .with_compatibility("cc_library_shared, cc_library_static, cc_library, android_app, java_library, android_library, cc_test, cc_defaults, filegroup, apex, android_app_certificate, sh_binary, cc_genrule, genrule, java_test, java_defaults, soong_namespace, java_library_static, python_binary_host, python_library_host, android_test, bazel_module")
    );
    
    // Additional properties
    docs.insert(
        "generate_aidl_headers".to_string(),
        Documentation::new("Generate headers from AIDL files")
            .with_details(
                "Determines whether to generate headers from AIDL files."
            )
            .with_example(
                "```\ncc_library {\n    name: \"libexample\",\n    generate_aidl_headers: true,\n    aidl: {\n        export_aidl_headers: true,\n    },\n}\n```"
            )
            .with_version("1.0")
            .with_compatibility("cc_library, cc_library_shared, cc_library_static, cc_binary")
    );
    
    docs.insert(
        "aidl".to_string(),
        Documentation::new("AIDL-specific configuration")
            .with_details(
                "Configuration options for AIDL files."
            )
            .with_example(
                "```\ncc_library {\n    name: \"libexample\",\n    aidl: {\n        export_aidl_headers: true,\n        local_include_dirs: [\"include\"],\n    },\n}\n```"
            )
            .with_version("1.0")
            .with_compatibility("cc_library, cc_library_shared, cc_library_static, cc_binary, android_app")
    );
    
    docs.insert(
        "libs".to_string(),
        Documentation::new("General libraries to link against")
            .with_details(
                "List of libraries to link against. This property is a catch-all for libraries that can't be classified strictly as shared or static."
            )
            .with_example(
                "```\ncc_binary {\n    name: \"example\",\n    libs: [\"libexample\"],\n}\n```"
            )
            .with_version("1.0")
            .with_compatibility("cc_binary, cc_library, rust_binary, rust_library")
    );
    
    docs.insert(
        "header_libs".to_string(),
        Documentation::new("Header-only libraries")
            .with_details(
                "List of header-only libraries to include."
            )
            .with_example(
                "```\ncc_library {\n    name: \"libexample\",\n    header_libs: [\"libexample_headers\"],\n}\n```"
            )
            .with_version("1.0")
            .with_compatibility("cc_library, cc_library_shared, cc_library_static, cc_binary")
    );
    
    docs.insert(
        "static_executable".to_string(),
        Documentation::new("Create a statically linked executable")
            .with_details(
                "Set to true to create a statically linked executable."
            )
            .with_example(
                "```\ncc_binary {\n    name: \"example\",\n    static_executable: true,\n}\n```"
            )
            .with_version("1.0")
            .with_compatibility("cc_binary")
    );
    
    docs.insert(
        "visibility".to_string(),
        Documentation::new("Controls which modules can depend on this module")
            .with_details(
                "Controls which modules can depend on this module. Can be a list of specific modules, \"//visibility:public\" for any module, or \"//visibility:private\" for only this package."
            )
            .with_example(
                "```\ncc_library {\n    name: \"libexample\",\n    visibility: [\"//example/package\", \"//other/package\"],\n}\n```"
            )
            .with_version("1.0")
            .with_compatibility("cc_library, cc_library_shared, cc_library_static, cc_binary, java_library, android_app")
    );
    
    docs.insert(
        "rustlibs".to_string(),
        Documentation::new("Rust libraries to link against")
            .with_details(
                "List of Rust libraries to link against."
            )
            .with_example(
                "```\nrust_binary {\n    name: \"example\",\n    rustlibs: [\"libexample\"],\n}\n```"
            )
            .with_version("1.0")
            .with_compatibility("rust_binary, rust_library, rust_test")
    );
    
    docs.insert(
        "proc_macros".to_string(),
        Documentation::new("Rust procedural macros to use")
            .with_details(
                "List of Rust procedural macros to use during compilation."
            )
            .with_example(
                "```\nrust_library {\n    name: \"libexample\",\n    proc_macros: [\"libprocmacro\"],\n}\n```"
            )
            .with_version("1.0")
            .with_compatibility("rust_binary, rust_library, rust_test")
    );
    
    docs.insert(
        "features".to_string(),
        Documentation::new("Rust crate features to enable")
            .with_details(
                "List of Rust crate features to enable during compilation."
            )
            .with_example(
                "```\nrust_library {\n    name: \"libexample\",\n    features: [\"feature1\", \"feature2\"],\n}\n```"
            )
            .with_version("1.0")
            .with_compatibility("rust_binary, rust_library, rust_test")
    );
    
    docs.insert(
        "test_suites".to_string(),
        Documentation::new("Test suites this test belongs to")
            .with_details(
                "List of test suites this test belongs to."
            )
            .with_example(
                "```\ncc_test {\n    name: \"example_test\",\n    test_suites: [\"general-tests\"],\n}\n```"
            )
            .with_version("1.0")
            .with_compatibility("cc_test, java_test, rust_test")
    );
    
    docs.insert(
        "dist".to_string(),
        Documentation::new("Distribution configuration")
            .with_details(
                "Configuration for distributing the module."
            )
            .with_example(
                "```\ncc_binary {\n    name: \"example\",\n    dist: {\n        targets: [\"dist_target\"],\n        dest: \"example.bin\",\n    },\n}\n```"
            )
            .with_version("1.0")
            .with_compatibility("cc_binary, java_binary, android_app")
    );
    
    docs.insert(
        "privileged".to_string(),
        Documentation::new("Mark app as privileged")
            .with_details(
                "Set to true to mark the app as privileged. Privileged apps are installed in /system/priv-app."
            )
            .with_example(
                "```\nandroid_app {\n    name: \"example_app\",\n    privileged: true,\n}\n```"
            )
            .with_version("1.0")
            .with_compatibility("android_app, android_app_import")
    );
    
    docs
} 