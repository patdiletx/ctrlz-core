fn main() {
    // Configure protobuf paths for lance-file
    std::env::set_var("PROTOC", "C:\\Users\\Pat\\bin\\protoc.exe");
    std::env::set_var("PROTOC_INCLUDE", "C:\\Repos\\ctrlz\\protoc-temp\\include");
    
    tauri_build::build()
}
