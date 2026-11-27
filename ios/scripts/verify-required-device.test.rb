# Actual exported-IPA regression: run on the Mac, never fixture the signing tool.
require 'open3'
require 'rbconfig'
verifier, ipa, version, build, sha, missing_device = ARGV
abort 'Usage: TEST VERIFIER IPA VERSION BUILD SHA MISSING_DEVICE' unless missing_device
base = [RbConfig.ruby, verifier, ipa, version, build, sha]
[
  [base, 'Explicit required device UDID argument is mandatory'],
  [base + ['/dev/null', missing_device], 'Required device missing from exported profile']
].each do |args, diagnostic|
  output, error, status = Open3.capture3(*args)
  unless !status.success? && (output + error).include?(diagnostic)
    warn "Expected rejection: #{diagnostic}; exit=#{status.exitstatus}"
    warn output + error
    exit 1
  end
end
puts 'Static/local: missing and excluded device inputs rejected as required'