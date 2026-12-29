# Names of managed files, profiles and groups.
_tildr() {
    local kind=""
    local -a names

    if [[ "${words[CURRENT-1]}" == --profile ]]; then
        kind=profiles
    elif [[ "${words[CURRENT]}" != -* ]] && (( CURRENT >= 3 )); then
        case "${words[2]}" in
            cat|edit|del|restore|unlink|source-path|mv|diff|adopt|log|why)
                kind=files
                ;;
            profile)
                if [[ "${words[CURRENT-1]}" == (-f|--files) ]]; then
                    kind=files
                elif (( CURRENT >= 4 )); then
                    kind=profiles
                fi
                ;;
            group)
                if (( CURRENT == 4 )); then
                    kind=groups
                elif (( CURRENT > 4 )); then
                    kind=files
                fi
                ;;
        esac
    fi

    if [[ -n "$kind" ]]; then
        names=(${(f)"$(tildr __complete "$kind" "${words[CURRENT]}" 2>/dev/null)"})
        if (( ${#names} )); then
            compadd -Q -- "${names[@]// /\\ }"
            return
        fi
    fi
    _tildr_options "$@"
}
