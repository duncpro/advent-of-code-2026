https://adventofcode.com/2026/day/2

# Planning
If we arrange the waypoints in order in an array, the distance from
one waypoint a to the next b is the number we must add to a to get b,
assuming wrap around. That is, if adding a number to a exceeds the
length of the array, we subtract that distance and begin again
at the beginning of the array.

