import itertools
import sys

with open(sys.argv[1]) as f:
    words = f.readlines()
words = (s.strip() for s in words)
words = sorted(filter(lambda w: len(w) >= 6 and len(w) <= 10, words), key=len)

word_groups = itertools.groupby(words, len)
for word_group in word_groups:
    print(f"pub const WORDS_{word_group[0]}: &[&str] = &[")
    for w in word_group[1]:
        print(f'    "{w}",')
    print("];\n")

print("pub const WORDS: &[&[&str]] = &[")
for i in range(6, 11):
    print(f"    &WORDS_{i},")
print("];")
