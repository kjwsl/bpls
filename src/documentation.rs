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
            .with_compatibility("cc_library_shared, cc_library_static, cc_library, android_app, java_library, android_library, cc_test, cc_defaults, filegroup, apex, android_app_certificate, sh_binary, cc_genrule, genrule, java_test, java_defaults, soong_namespace, java_library_static, python_binary_host, python_library_host, android_test, bazel_module")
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
            .with_compatibility("cc_library_shared, cc_library_static, cc_library, android_app, java_library, android_library, cc_test, cc_defaults, filegroup, apex, android_app_certificate, sh_binary, cc_genrule, genrule, java_test, java_defaults, soong_namespace, java_library_static, python_binary_host, python_library_host, android_test, bazel_module")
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
            .with_compatibility("cc_library_shared, cc_library_static, cc_library, android_app, java_library, android_library, cc_test, cc_defaults, filegroup, apex, android_app_certificate, sh_binary, cc_genrule, genrule, java_test, java_defaults, soong_namespace, java_library_static, python_binary_host, python_library_host, android_test, bazel_module")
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

    // cpp_std
    docs.insert(
        "cpp_std".to_string(),
        Documentation::new("C++ standard to use for C++ files")
            .with_details(
                "Specifies the C++ standard version to use when compiling C++ source files.\n\
                \n\
                Common values include: \"c++11\", \"c++14\", \"c++17\", \"c++20\""
            )
            .with_example(
                "```\ncpp_std: \"c++17\",\n```"
            )
            .with_related(vec!["c_std"])
            .with_version("1.0")
            .with_compatibility("cc_library_shared, cc_library_static, cc_library, android_app, java_library, android_library, cc_test, cc_defaults, filegroup, apex, android_app_certificate, sh_binary, cc_genrule, genrule, java_test, java_defaults, soong_namespace, java_library_static, python_binary_host, python_library_host, android_test, bazel_module")
    );
    
    // c_std
    docs.insert(
        "c_std".to_string(),
        Documentation::new("C standard to use for C files")
            .with_details(
                "Specifies the C standard version to use when compiling C source files.\n\
                \n\
                Common values include: \"c99\", \"c11\", \"c17\""
            )
            .with_example(
                "```\nc_std: \"c11\",\n```"
            )
            .with_related(vec!["cpp_std"])
            .with_version("1.0")
            .with_compatibility("cc_library_shared, cc_library_static, cc_library, android_app, java_library, android_library, cc_test, cc_defaults, filegroup, apex, android_app_certificate, sh_binary, cc_genrule, genrule, java_test, java_defaults, soong_namespace, java_library_static, python_binary_host, python_library_host, android_test, bazel_module")
    );
    
    // sdk_version
    docs.insert(
        "sdk_version".to_string(),
        Documentation::new("Android SDK version to compile against")
            .with_details(
                "Specifies the Android SDK version to compile Java/Kotlin modules against.\n\
                \n\
                For Java modules, this is required. Use \"current\" for the current platform SDK version."
            )
            .with_example(
                "```\nsdk_version: \"current\",\n```"
            )
            .with_related(vec!["min_sdk_version"])
            .with_version("1.0")
            .with_compatibility("cc_library_shared, cc_library_static, cc_library, android_app, java_library, android_library, cc_test, cc_defaults, filegroup, apex, android_app_certificate, sh_binary, cc_genrule, genrule, java_test, java_defaults, soong_namespace, java_library_static, python_binary_host, python_library_host, android_test, bazel_module")
    );
    
    // min_sdk_version
    docs.insert(
        "min_sdk_version".to_string(),
        Documentation::new("Minimum Android SDK version supported by this module")
            .with_details(
                "Specifies the minimum Android SDK version that this module supports.\n\
                \n\
                This is used for APK targeting. If not specified, it defaults to the `sdk_version`."
            )
            .with_example(
                "```\nsdk_version: \"current\",\nmin_sdk_version: \"28\",\n```"
            )
            .with_related(vec!["sdk_version"])
            .with_version("1.0")
            .with_compatibility("cc_library_shared, cc_library_static, cc_library, android_app, java_library, android_library, cc_test, cc_defaults, filegroup, apex, android_app_certificate, sh_binary, cc_genrule, genrule, java_test, java_defaults, soong_namespace, java_library_static, python_binary_host, python_library_host, android_test, bazel_module")
    );
    
    // resource_dirs
    docs.insert(
        "resource_dirs".to_string(),
        Documentation::new("Directories containing Android resource files")
            .with_details(
                "List of directories containing Android resources (res/ directories) to be compiled into \
                the Android module.\n\
                \n\
                This property is used by android_app and android_library modules."
            )
            .with_example(
                "```\nresource_dirs: [\"res\"],\n```"
            )
            .with_related(vec!["manifest"])
            .with_version("1.0")
            .with_compatibility("cc_library_shared, cc_library_static, cc_library, android_app, java_library, android_library, cc_test, cc_defaults, filegroup, apex, android_app_certificate, sh_binary, cc_genrule, genrule, java_test, java_defaults, soong_namespace, java_library_static, python_binary_host, python_library_host, android_test, bazel_module")
    );
    
    // manifest
    docs.insert(
        "manifest".to_string(),
        Documentation::new("Path to the AndroidManifest.xml file")
            .with_details(
                "Specifies the path to the AndroidManifest.xml file for an Android module.\n\
                \n\
                If not specified, the build system will look for AndroidManifest.xml in the module's \
                directory."
            )
            .with_example(
                "```\nmanifest: \"AndroidManifest.xml\",\n```"
            )
            .with_related(vec!["resource_dirs"])
            .with_version("1.0")
            .with_compatibility("cc_library_shared, cc_library_static, cc_library, android_app, java_library, android_library, cc_test, cc_defaults, filegroup, apex, android_app_certificate, sh_binary, cc_genrule, genrule, java_test, java_defaults, soong_namespace, java_library_static, python_binary_host, python_library_host, android_test, bazel_module")
    );
    
    // certificate
    docs.insert(
        "certificate".to_string(),
        Documentation::new("Certificate used to sign an Android app")
            .with_details(
                "Specifies the certificate used to sign an Android application. This can be either the \
                name of an android_app_certificate module or one of the special values \"platform\", \
                \"shared\", \"testkey\", or \"networkstack\"."
            )
            .with_example(
                "```\ncertificate: \"platform\",\n```"
            )
            .with_version("1.0")
            .with_compatibility("cc_library_shared, cc_library_static, cc_library, android_app, java_library, android_library, cc_test, cc_defaults, filegroup, apex, android_app_certificate, sh_binary, cc_genrule, genrule, java_test, java_defaults, soong_namespace, java_library_static, python_binary_host, python_library_host, android_test, bazel_module")
    );
    
    // stem
    docs.insert(
        "stem".to_string(),
        Documentation::new("Base filename to use for the built module")
            .with_details(
                "Overrides the default base filename (stem) for the built module.\n\
                \n\
                By default, the file is named after the module's `name` property, but `stem` can \
                override this without affecting how the module is referenced by other modules."
            )
            .with_example(
                "```\nname: \"example\",\nstem: \"example-1.0\",\n```"
            )
            .with_version("1.0")
            .with_compatibility("cc_library_shared, cc_library_static, cc_library, android_app, java_library, android_library, cc_test, cc_defaults, filegroup, apex, android_app_certificate, sh_binary, cc_genrule, genrule, java_test, java_defaults, soong_namespace, java_library_static, python_binary_host, python_library_host, android_test, bazel_module")
    );
    
    // system_ext_specific
    docs.insert(
        "system_ext_specific".to_string(),
        Documentation::new("Boolean flag to build for the system_ext partition")
            .with_details(
                "When set to true, the module is built for the system_ext partition rather than the \
                system partition.\n\
                \n\
                This is mutually exclusive with `vendor` and `product_specific`."
            )
            .with_example(
                "```\nsystem_ext_specific: true,\n```"
            )
            .with_version("1.0")
            .with_compatibility("cc_library_shared, cc_library_static, cc_library, android_app, java_library, android_library, cc_test, cc_defaults, filegroup, apex, android_app_certificate, sh_binary, cc_genrule, genrule, java_test, java_defaults, soong_namespace, java_library_static, python_binary_host, python_library_host, android_test, bazel_module")
    );
    
    // product_specific
    docs.insert(
        "product_specific".to_string(),
        Documentation::new("Boolean flag to build for the product partition")
            .with_details(
                "When set to true, the module is built for the product partition rather than the \
                system partition.\n\
                \n\
                This is mutually exclusive with `vendor` and `system_ext_specific`."
            )
            .with_example(
                "```\nproduct_specific: true,\n```"
            )
            .with_version("1.0")
            .with_compatibility("cc_library_shared, cc_library_static, cc_library, android_app, java_library, android_library, cc_test, cc_defaults, filegroup, apex, android_app_certificate, sh_binary, cc_genrule, genrule, java_test, java_defaults, soong_namespace, java_library_static, python_binary_host, python_library_host, android_test, bazel_module")
    );
    
    // whole_static_libs
    docs.insert(
        "whole_static_libs".to_string(),
        Documentation::new("Static libraries to link in their entirety")
            .with_details(
                "Similar to static_libs, but forces the linker to include all object files from the \
                listed libraries, even those that don't resolve undefined symbols.\n\
                \n\
                This is useful when the static library has crucial initialization code that might not \
                be directly referenced."
            )
            .with_example(
                "```\nwhole_static_libs: [\"libexample_static\"],\n```"
            )
            .with_related(vec!["static_libs", "shared_libs"])
            .with_version("1.0")
            .with_compatibility("cc_library_shared, cc_library_static, cc_library, android_app, java_library, android_library, cc_test, cc_defaults, filegroup, apex, android_app_certificate, sh_binary, cc_genrule, genrule, java_test, java_defaults, soong_namespace, java_library_static, python_binary_host, python_library_host, android_test, bazel_module")
    );
    
    // rtti
    docs.insert(
        "rtti".to_string(),
        Documentation::new("Boolean flag to enable C++ runtime type information")
            .with_details(
                "Enables or disables C++ runtime type information (RTTI) support. When not specified, \
                RTTI is disabled by default in Android.\n\
                \n\
                Setting this to true adds the -frtti compiler flag."
            )
            .with_example(
                "```\nrtti: true,\n```"
            )
            .with_related(vec!["cpp_std"])
            .with_version("1.0")
            .with_compatibility("cc_library_shared, cc_library_static, cc_library, android_app, java_library, android_library, cc_test, cc_defaults, filegroup, apex, android_app_certificate, sh_binary, cc_genrule, genrule, java_test, java_defaults, soong_namespace, java_library_static, python_binary_host, python_library_host, android_test, bazel_module")
    );
    
    // stl
    docs.insert(
        "stl".to_string(),
        Documentation::new("Specifies which C++ Standard Library implementation to use")
            .with_details(
                "Specifies which C++ Standard Library implementation to use for this module.\n\
                \n\
                Valid values include \"libc++\", \"libc++_static\", and \"none\". The default is \"libc++\"."
            )
            .with_example(
                "```\nstl: \"libc++_static\",\n```"
            )
            .with_related(vec!["cpp_std"])
            .with_version("1.0")
            .with_compatibility("cc_library_shared, cc_library_static, cc_library, android_app, java_library, android_library, cc_test, cc_defaults, filegroup, apex, android_app_certificate, sh_binary, cc_genrule, genrule, java_test, java_defaults, soong_namespace, java_library_static, python_binary_host, python_library_host, android_test, bazel_module")
    );
    
    // sanitize
    docs.insert(
        "sanitize".to_string(),
        Documentation::new("Configures compiler sanitizers for detecting runtime issues")
            .with_details(
                "Configures compiler sanitizers (like Address Sanitizer) to detect memory and other errors \
                at runtime.\n\
                \n\
                Can include properties like `address`, `hwaddress`, `undefined`, etc."
            )
            .with_example(
                "```\nsanitize: {\n    address: true,\n    undefined: true,\n},\n```"
            )
            .with_version("1.0")
            .with_compatibility("cc_library_shared, cc_library_static, cc_library, android_app, java_library, android_library, cc_test, cc_defaults, filegroup, apex, android_app_certificate, sh_binary, cc_genrule, genrule, java_test, java_defaults, soong_namespace, java_library_static, python_binary_host, python_library_host, android_test, bazel_module")
    );
    
    // apex_available
    docs.insert(
        "apex_available".to_string(),
        Documentation::new("Specifies which APEX packages this module can be included in")
            .with_details(
                "Specifies which APEX packages this module can be included in. By default, modules \
                are not available to be included in APEX packages.\n\
                \n\
                Special values include \"//apex_available:platform\" (the module can be installed to /system) \
                and \"//apex_available:anyapex\" (the module can be included in any APEX)."
            )
            .with_example(
                "```\napex_available: [\n    \"//apex_available:platform\",\n    \"com.android.media\",\n],\n```"
            )
            .with_related(vec!["apex"])
            .with_version("1.0")
            .with_compatibility("cc_library, apex")
    );
    
    // java_resources
    docs.insert(
        "java_resources".to_string(),
        Documentation::new("Files to include in the JAR as resources")
            .with_details(
                "Lists files to be included in a JAR file as resources. These files will be accessible via \
                `Class.getResource()` or `ClassLoader.getResource()` at runtime."
            )
            .with_example(
                "```\njava_resources: [\n    \"res/values.xml\",\n    \"config/*.json\",\n],\n```"
            )
            .with_related(vec!["resource_dirs", "java_resource_dirs"])
            .with_version("1.0")
            .with_compatibility("cc_library_shared, cc_library_static, cc_library, android_app, java_library, android_library, cc_test, cc_defaults, filegroup, apex, android_app_certificate, sh_binary, cc_genrule, genrule, java_test, java_defaults, soong_namespace, java_library_static, python_binary_host, python_library_host, android_test, bazel_module")
    );
    
    // java_resource_dirs
    docs.insert(
        "java_resource_dirs".to_string(),
        Documentation::new("Directories to include in the JAR as resources")
            .with_details(
                "Lists directories whose contents will be included in the JAR file as resources. All files \
                in these directories will be accessible via `Class.getResource()` or `ClassLoader.getResource()` \
                at runtime."
            )
            .with_example(
                "```\njava_resource_dirs: [\"resources\"],\n```"
            )
            .with_related(vec!["java_resources", "resource_dirs"])
            .with_version("1.0")
            .with_compatibility("cc_library_shared, cc_library_static, cc_library, android_app, java_library, android_library, cc_test, cc_defaults, filegroup, apex, android_app_certificate, sh_binary, cc_genrule, genrule, java_test, java_defaults, soong_namespace, java_library_static, python_binary_host, python_library_host, android_test, bazel_module")
    );
    
    // proto
    docs.insert(
        "proto".to_string(),
        Documentation::new("Specifies protobuf configuration")
            .with_details(
                "Contains configuration for protobuf compilation, including source file location \
                and compilation options. Used to generate Java or C++ code from .proto files."
            )
            .with_example(
                "```\nproto: {\n    type: \"lite\",\n    include_dirs: [\"external/protobuf/src\"],\n},\n```"
            )
            .with_related(vec!["srcs"])
            .with_version("1.0")
            .with_compatibility("cc_library_shared, cc_library_static, cc_library, android_app, java_library, android_library, cc_test, cc_defaults, filegroup, apex, android_app_certificate, sh_binary, cc_genrule, genrule, java_test, java_defaults, soong_namespace, java_library_static, python_binary_host, python_library_host, android_test, bazel_module")
    );
    
    // optimize
    docs.insert(
        "optimize".to_string(),
        Documentation::new("Optimization flags for compilation")
            .with_details(
                "Controls the optimization level for C/C++ compilation. Common values include \
                `flags: [\"-O2\", \"-O3\"]` for high optimization, or `enabled: false` to disable optimization."
            )
            .with_example(
                "```\noptimize: {\n    enabled: true,\n    flags: [\"-O2\"],\n},\n```"
            )
            .with_related(vec!["cflags"])
            .with_version("1.0")
            .with_compatibility("cc_library_shared, cc_library_static, cc_library, android_app, java_library, android_library, cc_test, cc_defaults, filegroup, apex, android_app_certificate, sh_binary, cc_genrule, genrule, java_test, java_defaults, soong_namespace, java_library_static, python_binary_host, python_library_host, android_test, bazel_module")
    );
    
    // tidy
    docs.insert(
        "tidy".to_string(),
        Documentation::new("Controls clang-tidy checking for C/C++ modules")
            .with_details(
                "The tidy property configures clang-tidy static analysis for C/C++ modules. \
                It can be disabled entirely or configured with specific checks and flags."
            )
            .with_example(
                "```\ntidy: {\n    enabled: true,\n    checks: [\n        \"-*\",\n        \"android-*\",\n        \"cert-*\",\n    ],\n},\n```"
            )
            .with_related(vec!["cflags"])
            .with_version("1.0")
            .with_compatibility("cc_library_shared, cc_library_static, cc_library, android_app, java_library, android_library, cc_test, cc_defaults, filegroup, apex, android_app_certificate, sh_binary, cc_genrule, genrule, java_test, java_defaults, soong_namespace, java_library_static, python_binary_host, python_library_host, android_test, bazel_module")
    );
    
    // strip
    docs.insert(
        "strip".to_string(),
        Documentation::new("Controls symbol stripping in native binaries")
            .with_details(
                "The strip property controls how symbols are stripped from native binaries to reduce size. \
                Common values include `none` (no stripping), `all` (maximum stripping), or `keep_symbols` \
                (strip debug info but keep symbols)."
            )
            .with_example(
                "```\nstrip: {\n    keep_symbols: true,\n},\n```"
            )
            .with_version("1.0")
            .with_compatibility("cc_library_shared, cc_library_static, cc_library, android_app, java_library, android_library, cc_test, cc_defaults, filegroup, apex, android_app_certificate, sh_binary, cc_genrule, genrule, java_test, java_defaults, soong_namespace, java_library_static, python_binary_host, python_library_host, android_test, bazel_module")
    );
    
    // required
    docs.insert(
        "required".to_string(),
        Documentation::new("List of modules that must be installed with this module")
            .with_details(
                "When a module with required modules is installed, all of the required modules will \
                be installed as well, even if they would not normally be installed."
            )
            .with_example(
                "```\nrequired: [\n    \"required_module1\",\n    \"required_module2\",\n],\n```"
            )
            .with_version("1.0")
            .with_compatibility("cc_library_shared, cc_library_static, cc_library, android_app, java_library, android_library, cc_test, cc_defaults, filegroup, apex, android_app_certificate, sh_binary, cc_genrule, genrule, java_test, java_defaults, soong_namespace, java_library_static, python_binary_host, python_library_host, android_test, bazel_module")
    );
    
    // init_rc
    docs.insert(
        "init_rc".to_string(),
        Documentation::new("List of init.rc files for this module")
            .with_details(
                "List of init.rc files to be installed with this module. Init.rc files are used to configure \
                services and perform other initialization tasks at boot time."
            )
            .with_example(
                "```\ninit_rc: [\"my_service.rc\"],\n```"
            )
            .with_version("1.0")
            .with_compatibility("cc_library_shared, cc_library_static, cc_library, android_app, java_library, android_library, cc_test, cc_defaults, filegroup, apex, android_app_certificate, sh_binary, cc_genrule, genrule, java_test, java_defaults, soong_namespace, java_library_static, python_binary_host, python_library_host, android_test, bazel_module")
    );
    
    // vintf_fragments
    docs.insert(
        "vintf_fragments".to_string(),
        Documentation::new("List of VINTF manifest fragments for this module")
            .with_details(
                "List of VINTF manifest fragments to be installed with this module. VINTF (Vendor Interface) \
                manifest fragments define HAL (Hardware Abstraction Layer) interfaces provided by a HAL module."
            )
            .with_example(
                "```\nvintf_fragments: [\"manifest.xml\"],\n```"
            )
            .with_version("1.0")
            .with_compatibility("cc_library_shared, cc_library_static, cc_library, android_app, java_library, android_library, cc_test, cc_defaults, filegroup, apex, android_app_certificate, sh_binary, cc_genrule, genrule, java_test, java_defaults, soong_namespace, java_library_static, python_binary_host, python_library_host, android_test, bazel_module")
    );
    
    // native_coverage
    docs.insert(
        "native_coverage".to_string(),
        Documentation::new("Boolean flag to enable code coverage for native code")
            .with_details(
                "When set to true, the module will be built with code coverage instrumentation \
                for native code. This is used for measuring test coverage."
            )
            .with_example(
                "```\nnative_coverage: true,\n```"
            )
            .with_version("1.0")
            .with_compatibility("cc_library_shared, cc_library_static, cc_library, android_app, java_library, android_library, cc_test, cc_defaults, filegroup, apex, android_app_certificate, sh_binary, cc_genrule, genrule, java_test, java_defaults, soong_namespace, java_library_static, python_binary_host, python_library_host, android_test, bazel_module")
    );
    
    // coverage
    docs.insert(
        "coverage".to_string(),
        Documentation::new("Boolean flag to enable code coverage for Java code")
            .with_details(
                "When set to true, the module will be built with code coverage instrumentation \
                for Java code. This is used for measuring test coverage."
            )
            .with_example(
                "```\ncoverage: true,\n```"
            )
            .with_version("1.0")
            .with_compatibility("cc_library_shared, cc_library_static, cc_library, android_app, java_library, android_library, cc_test, cc_defaults, filegroup, apex, android_app_certificate, sh_binary, cc_genrule, genrule, java_test, java_defaults, soong_namespace, java_library_static, python_binary_host, python_library_host, android_test, bazel_module")
    );
    
    // owner
    docs.insert(
        "owner".to_string(),
        Documentation::new("Specifies the owner of this module")
            .with_details(
                "The owner property specifies the group or entity responsible for this module. \
                This is used for support purposes and to generate ownership documentation."
            )
            .with_example(
                "```\nowner: \"MyTeam\",\n```"
            )
            .with_version("1.0")
            .with_compatibility("cc_library_shared, cc_library_static, cc_library, android_app, java_library, android_library, cc_test, cc_defaults, filegroup, apex, android_app_certificate, sh_binary, cc_genrule, genrule, java_test, java_defaults, soong_namespace, java_library_static, python_binary_host, python_library_host, android_test, bazel_module")
    );
    
    docs
} 