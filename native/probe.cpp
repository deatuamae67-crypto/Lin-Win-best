#include <iostream>
#include <cstdint>
#include <limits>
int main() {
    static_assert(sizeof(std::uint32_t)==4);
    static_assert(sizeof(std::uint64_t)==8);
    if(sizeof(void*)!=4 && sizeof(void*)!=8) return 1;
    std::cout << "LINWIN_NATIVE_CPP_READY\n" << "pointer_bits=" << sizeof(void*)*8 << '\n';
    return 0;
}
