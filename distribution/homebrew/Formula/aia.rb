# typed: false
# frozen_string_literal: true

class Aia < Formula
    desc "AIA (Artificial Intelligence Archive) file format CLI tool"
    homepage "https://github.com/kartikey-ship-it/aia-format"
    version "1.0.0"

    if OS.mac?
      url "https://github.com/kartikey-ship-it/aia-format/releases/download/v1.0.0/aia-macos-universal"
      sha256 "PLACEHOLDER_MACOS_SHA256"
    elsif OS.linux?
      url "https://github.com/kartikey-ship-it/aia-format/releases/download/v1.0.0/aia-linux-x86_64"
      sha256 "PLACEHOLDER_LINUX_SHA256"
    end

    def install
      bin.install Dir["aia-*"].first => "aia"
    end

    test do
      system "#{bin}/aia", "--version"
    end
  end
