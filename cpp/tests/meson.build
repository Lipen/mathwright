project('mathwright_cpp_smoke', 'cpp',
  default_options: ['cpp_std=c++17', 'warning_level=2'])

mathwright_root = get_option('mathwright_root')
if mathwright_root == ''
  mathwright_root = meson.project_source_root() / '../..'
endif

cpp = meson.get_compiler('cpp')
deps = [dependency('threads')]

if host_machine.system() == 'linux'
  deps += cpp.find_library('m')
  deps += cpp.find_library('dl')
endif

mathwright_lib = cpp.find_library('mathwright_ffi',
  dirs: [
    mathwright_root / 'target' / 'release',
    mathwright_root / 'target' / 'debug',
  ],
)
deps += mathwright_lib

executable('mathwright_cpp_smoke', 'main.cpp',
  include_directories: include_directories(
    mathwright_root / 'include',
    mathwright_root / 'cpp' / 'include',
  ),
  dependencies: deps,
  install: false,
)
