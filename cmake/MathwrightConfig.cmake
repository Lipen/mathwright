include(CMakeFindDependencyMacro)

get_filename_component(_mathwright_bundled_root "${CMAKE_CURRENT_LIST_DIR}/.." ABSOLUTE)

set(Mathwright_ROOT "" CACHE PATH "Mathwright source or install root")
if(NOT Mathwright_ROOT)
    if(DEFINED MATHWRIGHT_ROOT AND NOT "${MATHWRIGHT_ROOT}" STREQUAL "")
        set(Mathwright_ROOT "${MATHWRIGHT_ROOT}")
    elseif(DEFINED ENV{MATHWRIGHT_ROOT} AND NOT "$ENV{MATHWRIGHT_ROOT}" STREQUAL "")
        set(Mathwright_ROOT "$ENV{MATHWRIGHT_ROOT}")
    else()
        set(Mathwright_ROOT "${_mathwright_bundled_root}")
    endif()
endif()

find_path(MATHWRIGHT_INCLUDE_DIR
    NAMES mathwright.hpp mathwright.h
    HINTS "${Mathwright_ROOT}/include"
)

find_library(MATHWRIGHT_LIBRARY
    NAMES mathwright_ffi
    HINTS
        "${Mathwright_ROOT}/target/release"
        "${Mathwright_ROOT}/target/debug"
        "${Mathwright_ROOT}/lib"
        "${Mathwright_ROOT}/lib64"
)

if(NOT MATHWRIGHT_INCLUDE_DIR)
    set(Mathwright_FOUND FALSE)
    set(Mathwright_NOT_FOUND_MESSAGE
        "Mathwright headers not found. Point MATHWRIGHT_INCLUDE_DIR or Mathwright_ROOT to the repository or install prefix.")
    return()
endif()

if(NOT MATHWRIGHT_LIBRARY)
    set(Mathwright_FOUND FALSE)
    set(Mathwright_NOT_FOUND_MESSAGE
        "Mathwright C ABI library (mathwright_ffi) not found. Build it with: cargo build --release -p mathwright-ffi")
    return()
endif()

find_dependency(Threads)

if(NOT TARGET Mathwright::mathwright)
    add_library(Mathwright::mathwright UNKNOWN IMPORTED)
    set_target_properties(Mathwright::mathwright PROPERTIES
        IMPORTED_LOCATION "${MATHWRIGHT_LIBRARY}"
        INTERFACE_INCLUDE_DIRECTORIES "${MATHWRIGHT_INCLUDE_DIR}"
    )
    set_property(TARGET Mathwright::mathwright APPEND PROPERTY
        INTERFACE_LINK_LIBRARIES Threads::Threads
    )
    if(CMAKE_DL_LIBS)
        set_property(TARGET Mathwright::mathwright APPEND PROPERTY
            INTERFACE_LINK_LIBRARIES ${CMAKE_DL_LIBS}
        )
    endif()
    if(UNIX AND NOT APPLE)
        set_property(TARGET Mathwright::mathwright APPEND PROPERTY
            INTERFACE_LINK_LIBRARIES m
        )
    endif()
endif()

set(Mathwright_FOUND TRUE)
