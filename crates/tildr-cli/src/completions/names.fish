
# Names of managed files, profiles and groups.
complete -c tildr -n "__fish_tildr_using_subcommand cat edit del restore unlink source-path mv diff adopt log why" -a "(tildr __complete files (commandline -ct) 2>/dev/null)"
complete -c tildr -n "__fish_tildr_using_subcommand add cat edit del restore unlink source-path diff list status" -l profile -r -f -a "(tildr __complete profiles 2>/dev/null)"
complete -c tildr -n "__fish_tildr_using_subcommand profile; and __fish_seen_subcommand_from add mv del rename list set match" -f -a "(tildr __complete profiles 2>/dev/null)"
complete -c tildr -n "__fish_tildr_using_subcommand profile; and __fish_seen_subcommand_from add mv" -s f -l files -r -a "(tildr __complete files (commandline -ct) 2>/dev/null)"
complete -c tildr -n "__fish_tildr_using_subcommand group; and __fish_seen_subcommand_from add rm delete rename apply unlink" -f -a "(tildr __complete groups 2>/dev/null)"
