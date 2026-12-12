export function getRelicSetId(relicId: number, relicSetId?: number | null): number {
    if (typeof relicSetId === "number" && Number.isInteger(relicSetId) && relicSetId > 0) return relicSetId;
    if (!Number.isSafeInteger(relicId) || relicId <= 0) return 0;
    return Math.trunc(relicId / 10) % 1000;
}
