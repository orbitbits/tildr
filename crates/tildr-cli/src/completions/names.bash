
# Names of managed files, profiles and groups.
_tildr_names() {
    local cur="${COMP_WORDS[COMP_CWORD]}"
    local prev="${COMP_WORDS[COMP_CWORD-1]}"
    local kind="" name

    if [[ "${prev}" == --profile ]]; then
        kind=profiles
    elif [[ "${cur}" != -* && "${COMP_CWORD}" -ge 2 ]]; then
        case "${COMP_WORDS[1]}" in
            cat|edit|del|restore|unlink|source-path|mv|diff|adopt|log|why)
                kind=files
                ;;
            profile)
                if [[ "${prev}" == -f || "${prev}" == --files ]]; then
                    kind=files
                elif [[ "${COMP_CWORD}" -ge 3 ]]; then
                    kind=profiles
                fi
                ;;
            group)
                if [[ "${COMP_CWORD}" -eq 3 ]]; then
                    kind=groups
                elif [[ "${COMP_CWORD}" -gt 3 ]]; then
                    kind=files
                fi
                ;;
        esac
    fi

    if [[ -n "${kind}" ]]; then
        COMPREPLY=()
        while IFS= read -r name; do
            COMPREPLY+=("${name// /\\ }")
        done < <(tildr __complete "${kind}" "${cur}" 2>/dev/null)
        [[ "${#COMPREPLY[@]}" -gt 0 ]] && return 0
    fi
    _tildr "$@"
}

complete -F _tildr_names -o bashdefault -o default tildr
