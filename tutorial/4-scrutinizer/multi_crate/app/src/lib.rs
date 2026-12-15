// `secret` goes to `helper::combine`, which sends only its second argument.
#[pear::scrutinizer_pure]
pub fn keeps(secret: u32, public: u32) -> u32 {
    helper::combine(secret, public)
}

// `secret` goes to `helper::log`, which sends it.
#[pear::scrutinizer_impure]
pub fn leaks(secret: u32, public: u32) -> u32 {
    helper::log(secret);
    public
}
