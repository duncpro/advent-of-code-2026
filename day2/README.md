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

It feels like there should be a way to do this in just O(n).

Lets say we don't double the array.

The difference between the indices will be negative if b occurs 
before a.

In this case, we would need to add the difference of the length
of the array and a.

Then we would need to add the negative distance to the position of a
to get b's position in the array.

Then we sum those two numbers together.

If we do it this way, have a constant number of operations.
No more O(m) search per entry. So we end up with runtime omplexity O(n).

Can we do even better than this?

No I don't think so.
