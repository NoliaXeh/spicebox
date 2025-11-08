cmake_minimum_required(VERSION 3.14)
project(salt_c_examples C)
include_directories(../../crates/salt/ffi/include)
add_executable(subscribe_instrument examples/subscribe_instrument.c)
