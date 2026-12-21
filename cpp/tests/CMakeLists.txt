cmake_minimum_required(VERSION 3.20)
project(mathwright_cpp_smoke LANGUAGES CXX)

set(CMAKE_CXX_STANDARD 17)
set(CMAKE_CXX_STANDARD_REQUIRED ON)
set(CMAKE_CXX_EXTENSIONS OFF)

find_package(Mathwright 0.4 CONFIG REQUIRED)

add_executable(mathwright_cpp_smoke main.cpp)
target_link_libraries(mathwright_cpp_smoke PRIVATE Mathwright::mathwright)
