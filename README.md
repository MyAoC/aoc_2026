# Advent of Code 2026
- Feel free to use this solution for your own purposes.

> Insert `input.txt` file for your desired day in the right folder

- [x] 2/2 Day 01 solution
- [x] 2/2 Day 02 solution
- [ ] 0/2 Day 03 solution
- [ ] 0/2 Day 04 solution
- [ ] 0/2 Day 05 solution
- [ ] 0/2 Day 06 solution
- [ ] 0/2 Day 07 solution
- [ ] 0/2 Day 08 solution
- [ ] 0/2 Day 09 solution
- [ ] 0/2 Day 10 solution
- [ ] 0/2 Day 11 solution
- [ ] 0/2 Day 12 solution

## Day 01 solution description
 - `sort_unstable()` to sort numbers high to low 
 - merge duplicated items via `chunk_by()`
 - sort'em again using `sort_by_key()` by length
 - flatten the sorted groups to one array
 - get first 3 values multiply each by other
 - get last 3 values multiply each by other

 
## Day 02 solution description
 - Defined an array of those 6 chars
 - The distance between those chars was calculated based on distance of those item in the array
 - For the 2nd task, there was created a second array, with the longest possible way.
 - Vector of characters was sorted with `sort_by_key()` based on this new array.
 - Then again calculated the distance based on the previous array.
 - If you want to use this solution, add your starting poin on the begining (r)
