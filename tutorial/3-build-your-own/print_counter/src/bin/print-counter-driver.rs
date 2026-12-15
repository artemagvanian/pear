fn main() {
    rustc_plugin::driver_main(print_counter::PrintCounter);
}
