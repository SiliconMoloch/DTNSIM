# Allow fetching different versions from ccsds-dtn-reference-scenarios submodules

SOURCE="external/ccsds-dtn-reference-scenarios"
DEST="scenarios"

mkdir -p "$DEST"

for dossier in "$SOURCE"/*/; do
    [ -d "$dossier" ] || continue

    name=$(basename "$dossier")

    for version in "$dossier"/v*/; do
        [ -d "$version" ] || continue

        version_name=$(basename "$version")

        cp -r "$version" "$DEST/${name}_${version_name}"
    done
done

