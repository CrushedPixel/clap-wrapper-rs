cmake_minimum_required(VERSION 3.27)
project("${PLUGIN_NAME}" LANGUAGES C CXX OBJC OBJCXX)
set(CMAKE_CXX_STANDARD 17)
set(CMAKE_OBJCXX_STANDARD 17)

# The Rust archive contains one architecture for the configured SDK.
set(CMAKE_XCODE_ATTRIBUTE_ONLY_ACTIVE_ARCH NO)
set(CMAKE_XCODE_ATTRIBUTE_CODE_SIGN_STYLE Automatic)
set(CLAP_SDK_ROOT "${CMAKE_CURRENT_SOURCE_DIR}/../../external/clap")
add_subdirectory("${WRAPPER_DIR}" clap-wrapper EXCLUDE_FROM_ALL)

# The extension and the standalone both instantiate the statically linked entry.
add_executable(AudioUnit)
target_add_auv3_wrapper(
    TARGET AudioUnit
    # The Rust plugin shares main-thread state with its editor.
    IOS_MAIN_QUEUE
    OUTPUT_NAME "${PLUGIN_NAME}"
    BUNDLE_IDENTIFIER "${APP_ID}.auv3"
    BUNDLE_VERSION "${PLUGIN_VERSION}"
    MANUFACTURER_NAME "${VENDOR}"
    MANUFACTURER_CODE "${AU_MANUFACTURER}"
    INSTRUMENT_TYPE "${AU_TYPE}"
    SUBTYPE_CODE "${AU_SUBTYPE}"
)
set_target_properties(AudioUnit PROPERTIES
    XCODE_ATTRIBUTE_APPLICATION_EXTENSION_API_ONLY YES
    XCODE_ATTRIBUTE_SKIP_INSTALL YES)

add_executable(Standalone)
target_add_auv3_standalone_ios_wrapper(
    TARGET Standalone
    AUV3_TARGET AudioUnit
    OUTPUT_NAME "${PLUGIN_NAME}"
    BUNDLE_IDENTIFIER "${APP_ID}"
    BUNDLE_VERSION "${PLUGIN_VERSION}"
    AU_TYPE "${AU_TYPE}"
    AU_SUBTYPE "${AU_SUBTYPE}"
    AU_MANUFACTURER "${AU_MANUFACTURER}"
    ICON_ASSET_CATALOG "${ICON_ASSET_CATALOG}"
)
set_target_properties(Standalone PROPERTIES XCODE_GENERATE_SCHEME YES)

foreach(target AudioUnit Standalone)
    # Keep Xcode Run and command-line builds on the same provisioning profile.
    if(IOS_PROVISIONING_PROFILE)
        set_target_properties(${target} PROPERTIES
            XCODE_ATTRIBUTE_CODE_SIGN_STYLE Manual
            XCODE_ATTRIBUTE_CODE_SIGN_IDENTITY "Apple Development"
            XCODE_ATTRIBUTE_PROVISIONING_PROFILE_SPECIFIER "${IOS_PROVISIONING_PROFILE}")
    endif()
    target_link_libraries(${target} PRIVATE "${CLAP_ARCHIVE}" "-framework WebKit" iconv)
    if(IS_DIRECTORY "${PRESETS_DIR}")
        target_sources(${target} PRIVATE "${PRESETS_DIR}")
        set_source_files_properties("${PRESETS_DIR}" PROPERTIES MACOSX_PACKAGE_LOCATION Resources)
    endif()
endforeach()
