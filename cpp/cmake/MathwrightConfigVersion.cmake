set(PACKAGE_VERSION "0.0.0")
foreach(_mathwright_version_file
    "${CMAKE_CURRENT_LIST_DIR}/../../Cargo.toml"
    "${CMAKE_CURRENT_LIST_DIR}/../../../Cargo.toml"
)
    if(EXISTS "${_mathwright_version_file}")
        file(STRINGS "${_mathwright_version_file}" _mathwright_version_line REGEX "^version = \"")
        if(_mathwright_version_line MATCHES "^version = \"([^\"]+)\"")
            set(PACKAGE_VERSION "${CMAKE_MATCH_1}")
            break()
        endif()
    endif()
endforeach()

if(PACKAGE_FIND_VERSION)
    if(PACKAGE_VERSION VERSION_LESS PACKAGE_FIND_VERSION)
        set(PACKAGE_VERSION_COMPATIBLE FALSE)
    else()
        set(PACKAGE_VERSION_COMPATIBLE TRUE)
        if(PACKAGE_FIND_VERSION STREQUAL PACKAGE_VERSION)
            set(PACKAGE_VERSION_EXACT TRUE)
        endif()
    endif()
endif()
