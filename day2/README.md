https://adventofcode.com/2026/day/2

# Planning
If we arrange the waypoints in order in an array, the distance from
one waypoint a to the next b is the number we must add to a to get b,
assuming wrap around. That is, if adding a number to a exceeds the
length of the array, we subtract that distance and begin again
at the beginning of the array.

Another idea is to just make the array the string repeated twice.
We always start at the left most occurence of the character.

What would be the complexity of this approach?

Naively linear scan from left to right for the current position.
Then, continue the scan until we reach the target position.
That is O(m).

We have to do this for every character in our input so this is O(m*n).
