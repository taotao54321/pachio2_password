# NES Pachio-kun 2 (J) password library

## CLI usage

```sh
# load game state from password
cargo run --example=load -- 'ぼやぺぐどぞしむてぱぺとぶずぱぽそひびぷ' > state.json

# save game state to password
cargo run --example=save -- state.json

# enumerate shortest passwords
cargo run --example=shortest --
```
