fn main() {
    let twelve_days_gifts = [("first", "A partridge in a pear tree"), ("second", "Two turtle doves and"),
        ("third", "Three french hens"), ("fourth", "Four calling birds"), ("fifth", "Five golden rings"),
        ("sixth", "Six geese a-laying"), ("seventh", "Seven swans a-swimming"), ("eighth", "Eight maids a-milking"),
        ("ninth", "Nine ladies dancing"), ("tenth", "Ten lords a-leaping"), ("eleventh", "Eleven pipers piping"), 
        ("twelfth", "Twelve drummers drumming")
    ];
    for num in 0..12 {
        let mut gifts_lyrics = format!("On the {} day of Christmas, my true love sent to me\n", twelve_days_gifts[num].0);
        for j in (0..=num).rev() {
            gifts_lyrics.push_str(twelve_days_gifts[j].1);
            gifts_lyrics.push_str("\n");
        }
        println!("{gifts_lyrics}");
    }
}

