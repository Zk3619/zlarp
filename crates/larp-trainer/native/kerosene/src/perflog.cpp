// perf_log=1's per-step timings (Kerosene 0.11.1).
//
// Upstream defines these in main.cpp, beside the frame loop that times each step and prints the slowest every 10 s
// ("perf:" lines). This build replaces that entry point with the host's: there is no frame loop of Kerosene's own to
// time, so a step that times itself is dropped and the log stays off. The calls stay in the modules (wearlook's guard
// times its own pass) so the code keeps the shape of the original.
#include "core.h"

namespace perflog {

bool on() { return false; }

void add(const char*, double) {}

}  // namespace perflog
