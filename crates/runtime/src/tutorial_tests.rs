#[test]
fn new_runs_ignore_saved_tutorial_choices() {
    let lua = mlua::Lua::new();
    lua.load(
        r#"
        G = {SETTINGS = {
            tutorial_complete = true,
            tutorial_progress = {
                forced_shop = {'j_joker', 'c_empress'},
                forced_voucher = 'v_grabber',
                forced_tags = {'tag_handy', 'tag_garbage'},
                completed_parts = {big_blind = true},
            },
        }}
        Game = {start_run = function(self, args)
            local settings = G.SETTINGS
            local progress = settings.tutorial_progress
            self.seed = args.seed
                or not (settings.tutorial_complete or progress.completed_parts.big_blind)
                    and 'TUTORIAL'
                or 'random'
            self.voucher = progress and progress.forced_voucher or 'random'
            self.tag = progress and progress.forced_tags and progress.forced_tags[1] or 'random'
        end}
        "#,
    )
    .exec()
    .unwrap();
    lua.load(include_str!("compat/tutorial.lua"))
        .exec()
        .unwrap();
    lua.load(
        r#"
        local function check()
            Game:start_run({})
            assert(Game.seed == 'random', Game.seed)
            assert(Game.voucher == 'random', Game.voucher)
            assert(Game.tag == 'random', Game.tag)
        end
        check()
        G.SETTINGS = {tutorial_complete = false}
        check()
        "#,
    )
    .exec()
    .unwrap();
}
