// The assembly mate vocabulary shared by the tree rows and the mate panel.
//
// The host persists `kind` tokens (`coincident`, `distance`, `parallel`,
// `angle`, `perpendicular`, `lock`, `concentric`, `tangent`, `symmetric`); every label resolves through
// the catalog, and an unknown token is shown verbatim instead of inventing a
// translated name.
export type MateKindToken =
  | 'coincident'
  | 'distance'
  | 'parallel'
  | 'angle'
  | 'perpendicular'
  | 'lock'
  | 'concentric'
  | 'tangent'
  | 'symmetric';

export function mateKindKey(token: string): string | null {
  switch (token) {
    case 'coincident': return 'assembly.mate.coincident';
    case 'distance': return 'assembly.mate.distance';
    case 'parallel': return 'assembly.mate.parallel';
    case 'angle': return 'assembly.mate.angle';
    case 'perpendicular': return 'assembly.mate.perpendicular';
    case 'lock': return 'assembly.mate.lock';
    case 'concentric': return 'assembly.mate.concentric';
    case 'tangent': return 'assembly.mate.tangent';
    case 'symmetric': return 'assembly.mate.symmetric';
    default: return null;
  }
}
