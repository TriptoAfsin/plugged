# The Homebrew cask, kept in the tap as Casks/plugged.rb. The tap's Update
# workflow fills in the version and both checksums for each release, installs
# the result on Apple silicon and Intel runners, and commits it only if the
# app installs, opens its command line and has no quarantine flag left. This
# copy is the template it starts from (read from the release's tag).
cask "plugged" do
  arch arm: "aarch64", intel: "x86_64"

  version "0.0.0"
  sha256 arm:   "0000000000000000000000000000000000000000000000000000000000000000",
         intel: "0000000000000000000000000000000000000000000000000000000000000000"

  url "https://github.com/TriptoAfsin/plugged/releases/download/v#{version}/Plugged_#{version}_#{arch}.dmg"
  name "Plugged"
  desc "See what's plugged in, how it's connected, and whether it runs at full speed"
  homepage "https://github.com/TriptoAfsin/plugged"

  livecheck do
    url :url
    strategy :github_latest
  end

  depends_on macos: :ventura

  app "Plugged.app"
  binary "#{appdir}/Plugged.app/Contents/MacOS/plugged"

  # The app is ad-hoc signed but not notarised yet, so Gatekeeper reports a
  # quarantined copy as damaged. Remove only the quarantine flag (the
  # signature and every other attribute stay); a missing flag isn't an error.
  postflight_steps do
    run "/usr/bin/xattr",
        args:         ["-dr", "com.apple.quarantine", "{{appdir}}/Plugged.app"],
        must_succeed: false,
        print_stderr: false
  end

  # Upgrades and uninstalls quit a running copy first.
  uninstall quit: "io.github.TriptoAfsin.Plugged"

  zap trash: [
    "~/Library/Application Support/io.github.TriptoAfsin.Plugged",
    "~/Library/Caches/io.github.TriptoAfsin.Plugged",
    "~/Library/LaunchAgents/io.github.TriptoAfsin.Plugged.plist",
    "~/Library/Preferences/io.github.TriptoAfsin.Plugged.plist",
    "~/Library/Saved Application State/io.github.TriptoAfsin.Plugged.savedState",
  ]

  caveats <<~EOS
    Plugged is ad-hoc signed but not notarised by Apple yet. This cask removes
    macOS's quarantine flag after installing, so Plugged opens normally.
    The command line is on your PATH as `plugged` (try `plugged list`).
  EOS
end
