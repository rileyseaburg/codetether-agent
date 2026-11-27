#!/usr/bin/env ruby
# Verify the exported IPA, not merely the archive's development signature.
require 'digest'
require 'json'
require 'open3'
require 'tmpdir'
require 'time'
require_relative 'plist-decode'
def command(*args, input: '')
  output, error, status = Open3.capture3(*args, stdin_data: input)
  abort "#{args.first}: #{error} #{output}" unless status.success?
  output
end
ipa = File.expand_path(ARGV.fetch(0))
version, build, expected = ARGV.drop(1)
device = ARGV[5]
abort 'Explicit required device UDID argument is mandatory' unless device&.match?(/\A(?:[A-Fa-f0-9]{8}-[A-Fa-f0-9]{16}|[A-Fa-f0-9]{40})\z/)
abort 'Usage: verify-adhoc.rb IPA VERSION BUILD SHA256' unless
  version&.match?(/\A\d+\.\d+\.\d+\z/) && build&.match?(/\A[1-9]\d*\z/) && expected&.match?(/\A[a-f0-9]{64}\z/)
abort 'IPA checksum mismatch' unless Digest::SHA256.file(ipa).hexdigest == expected
Dir.mktmpdir('codetether-ipa-verify-') do |directory|
  command('ditto', '-x', '-k', ipa, directory)
  apps = Dir.glob(File.join(directory, 'Payload', '*.app'))
  abort 'Expected exactly one app' unless apps.length == 1
  app = apps.first
  command('codesign', '--verify', '--deep', '--strict', app)
  info = plist(File.read(File.join(app, 'Info.plist')))
  profile = plist(command('security', 'cms', '-D', '-i', File.join(app, 'embedded.mobileprovision')))
  entitlements = plist(command('codesign', '-d', '--entitlements', ':-', app))
  abort 'Wrong bundle or version' unless info['CFBundleIdentifier'] == 'run.codetether.ios' &&
    info['CFBundleShortVersionString'] == version && info['CFBundleVersion'] == build
  abort 'Required device missing from exported profile' unless profile.fetch('ProvisionedDevices').include?(device)
  abort 'Provisioning profile expired' unless Time.parse(profile.fetch('ExpirationDate')) > Time.now
  abort 'Debug entitlement present' unless entitlements['get-task-allow'] == false
  abort 'Wrong Apple team' unless entitlements['application-identifier'] == 'J9YRM3U37D.run.codetether.ios'
  evidence = JSON.pretty_generate(validation_level: 'static/local', sha256: expected,
    signature: 'strict verification succeeded', bundle_id: info['CFBundleIdentifier'],
    version: version, build: build, required_device_in_profile: true, profile_uuid: profile['UUID'],
    required_device_sha256: Digest::SHA256.hexdigest(device),
    profile_device_count: profile.fetch('ProvisionedDevices').length,
    profile_expires: profile['ExpirationDate'], debug_entitlement: false,
    application_identifier: entitlements['application-identifier'],
    keychain_access_groups: entitlements.fetch('keychain-access-groups', []),
    background_modes: info.fetch('UIBackgroundModes', []),
    camera_usage_description: info['NSCameraUsageDescription'])
  File.write(ARGV[4], evidence + "\n") if ARGV[4]
  puts evidence
end