// Local syntax gate for POINTCLOUDATTACH / -POINTCLOUDATTACH.
//
// The host owns the file read, point-cloud decode, embedded resource and UCS
// placement. This predicate only admits the documented shape:
// `POINTCLOUDATTACH <path> [<x> <y> <z> [<scale>]]`.
import { isSignedDecimal, tokens } from './argument-clip-grammar.ts';

/** `POINTCLOUDATTACH <path> [<x> <y> <z> [<scale>]]`. */
export function isPointCloudAttachArgument(argument: string): boolean {
  const parts = tokens(argument);
  if (parts.length === 1) return parts[0].length > 0;
  if (parts.length !== 4 && parts.length !== 5) return false;
  return parts.slice(1).every(isSignedDecimal);
}

/**
 * The point-cloud attach admission rows. The dashed spelling shares the same
 * grammar and the same implementation on both sides.
 */
export const POINTCLOUD_ATTACH_ARGUMENT_COMMANDS = Object.freeze({
  POINTCLOUDATTACH: Object.freeze({ parse: isPointCloudAttachArgument }),
  '-POINTCLOUDATTACH': Object.freeze({ parse: isPointCloudAttachArgument }),
});
