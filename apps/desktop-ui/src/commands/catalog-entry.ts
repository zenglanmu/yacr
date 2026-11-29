/** One entry of the chrome's display catalog (shared by every catalog slice). */
export interface CommandCatalogEntry {
  readonly id: string;
  readonly labelKey: string;
  readonly icon: string;
  readonly group: string;
}
