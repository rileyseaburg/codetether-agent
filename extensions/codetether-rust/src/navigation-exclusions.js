'use strict';
const path = require('node:path');
const defaults = ['.codetether-worktrees', 'codetether-worktrees'];

/** Resolve literal workspace-relative directories; never exclude the root or its ancestors. */
function directories(config, root) {
  if (!root) return [];
  const entries = config?.get('navigation.excludeDirectories', defaults) ?? defaults;
  if (!Array.isArray(entries)) return [];
  return [...new Set(entries.flatMap(entry => {
    if (typeof entry !== 'string' || !entry.trim() || /[*?\[\]{}\0]/.test(entry)
      || path.win32.isAbsolute(entry) || path.posix.isAbsolute(entry) || /^[a-z]:/i.test(entry)) return [];
    const resolved = path.resolve(root, entry.replaceAll('\\', '/'));
    const relative = path.relative(root, resolved);
    return relative && relative !== '..' && !relative.startsWith(`..${path.sep}`)
      && !path.isAbsolute(relative) ? [resolved] : [];
  }))];
}

/** Path-component comparison avoids excluding similarly named sibling folders. */
function excluded(uri, dirs) {
  if (!uri?.fsPath || (uri.scheme && uri.scheme !== 'file')) return false;
  return dirs.some(dir => {
    const relative = path.relative(dir, uri.fsPath);
    return !relative || (relative !== '..' && !relative.startsWith(`..${path.sep}`) && !path.isAbsolute(relative));
  });
}

/** Filter standard locations and definition links, preserving null/single results. */
function visible(result, dirs) {
  const allowed = item => !excluded(item?.targetUri || item?.uri || item?.location?.uri, dirs);
  return Array.isArray(result) ? result.filter(allowed) : result && !allowed(result) ? null : result;
}
module.exports = { directories, excluded, visible };