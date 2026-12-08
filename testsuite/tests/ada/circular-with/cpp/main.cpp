#include "test1.h"
#include "test2.h"

#include <iostream>

int main() {
    std::cout << test2::convert(test1::convert(1)) << "\n";
}
