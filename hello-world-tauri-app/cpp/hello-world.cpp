#include <iostream>
#include <string>

int main() {
    std::cout << "\n========================================" << std::endl;
    std::cout << "  Hello World - Tauri Binary Runner" << std::endl;
    std::cout << "========================================" << std::endl;
    
    #ifdef _WIN32
        std::cout << "  Platform: Windows" << std::endl;
    #elif __linux__
        std::cout << "  Platform: Linux" << std::endl;
    #else
        std::cout << "  Platform: Unknown" << std::endl;
    #endif
    
    std::cout << "  Status: Binary executed successfully!" << std::endl;
    std::cout << "========================================\n" << std::endl;
    
    return 0;
}
