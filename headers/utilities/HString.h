#pragma once
#include "../windissect_forwards.h"

// Reconstructed from oleaut32.dll by Windissect. 3 member(s).
namespace Microsoft::WRL::Wrappers {
class HString {
public:
    // Category: Accessor | Source: PDB Internal
    // Symbol: ?GetAddressOf@HString@Wrappers@WRL@Microsoft@@QEAAPEAPEAUHSTRING__@@XZ
    HSTRING__* * GetAddressOf();
    // Category: Accessor | Source: PDB Internal
    // Symbol: ?GetRawBuffer@HString@Wrappers@WRL@Microsoft@@QEBAPEBGPEAI@Z
    unsigned short const * GetRawBuffer(unsigned int *) const;
    // Category: Dtor | Source: PDB Internal
    // Symbol: ??1HString@Wrappers@WRL@Microsoft@@QEAA@XZ
    ~HString();
};
} // namespace Microsoft::WRL::Wrappers
