# Built by packaging/build.sh, which prepares the files and passes tildr_root,
# tildr_version, tildr_release and tildr_date.

# The binary is already built and stripped.
%global debug_package %{nil}
%global __strip /bin/true
%global use_source_date_epoch_as_buildtime 1
%global clamp_mtime_to_source_date_epoch 1
%global source_date_epoch_from_changelog 0
# The Nautilus plugin is loaded by Nautilus, not run or compiled by this package.
%global __brp_python_bytecompile %{nil}

Name:           tildr
Version:        %{tildr_version}
Release:        %{tildr_release}
Summary:        Declarative manager for your HOME directory
License:        AGPL-3.0-only
URL:            https://orbitbits.com/tildr

Requires:       git
Requires:       less
Suggests:       nautilus-python
Suggests:       dolphin

%description
Tildr manages and reproduces the HOME directory with symbolic links and Git, on
one or more machines, with profiles for what changes between them.

It includes plugins for the Nautilus and Dolphin file managers.

%install
mkdir -p %{buildroot}
cp -a %{tildr_root}/. %{buildroot}/

%files
%dir /usr/share/licenses/tildr
%license /usr/share/licenses/tildr/LICENSE
%dir /usr/share/doc/tildr
%doc /usr/share/doc/tildr/*
/usr/bin/tildr
/usr/share/man/man1/tildr*.1*
%dir /usr/share/nautilus-python
%dir /usr/share/nautilus-python/extensions
/usr/share/nautilus-python/extensions/tildr.py
%dir /usr/share/kio
%dir /usr/share/kio/servicemenus
/usr/share/kio/servicemenus/tildr.desktop

%changelog
* %{tildr_date} William Canin <hello.williamcanin@gmail.com> - %{tildr_version}-%{tildr_release}
- See /usr/share/doc/tildr/CHANGELOG.md
