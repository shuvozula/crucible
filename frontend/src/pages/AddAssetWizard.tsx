import React, { useEffect, useMemo, useRef, useState } from 'react';
import { api, moduleNavigator, McMasterProductInfo } from '../services/api';

// ============================================
// Add Asset Wizard (spec: docs/add-asset-wizard.md)
// ============================================
//
// Step-based capture for new assets:
//   1. Pick asset type (Make / Buy; Outsource is planned but disabled)
//   2a. Make -> asset details + CAD drawing upload, then a BOM step
//   2b. Buy  -> vendor picker (every row of the `vendors` table) + product
//              link pasted back from the vendor site, then item details
//   3. Review summary -> POST /api/assets (+ BOM link/create follow-up)

type AssetType = 'make' | 'buy';
type BomChoice = 'skip' | 'existing' | 'new';

interface CadDrawingFile {
  name: string;
  size: number;
  /** Base64 payload WITHOUT the data-URL prefix. */
  base64: string;
}

interface WizardForm {
  assetType: AssetType | null;
  // Identity (both flows)
  assetCode: string;
  name: string;
  description: string;
  uomId: number | '';
  weight: string;
  dimensions: string;
  // Make flow
  cadDrawing: CadDrawingFile | null;
  bomChoice: BomChoice;
  existingBomId: number | '';
  // Buy flow
  vendorId: number | null;
  productUrl: string;
  unitCost: string;
  /** Shop-equipment tag (decision 6, spec 2026-12-24): registering a machine
   *  type outside the 31 seeded ones so it can be given instances on the
   *  Equipment page. */
  isEquipment: boolean;
}

const INITIAL_FORM: WizardForm = {
  assetType: null,
  assetCode: '',
  name: '',
  description: '',
  uomId: '',
  weight: '',
  dimensions: '',
  cadDrawing: null,
  bomChoice: 'skip',
  existingBomId: '',
  vendorId: null,
  productUrl: '',
  unitCost: '',
  isEquipment: false,
};

/** Max CAD drawing size (binary). The backend allows ~14 MiB of JSON body,
 *  which comfortably fits a 10 MiB file after base64 encoding. */
const MAX_DRAWING_BYTES = 10 * 1024 * 1024;

const inputClass =
  'w-full px-3 py-2 bg-[#27272a] border border-[#3f3f46] rounded-md text-[#fafafa] text-sm focus:outline-none focus:ring-2 focus:ring-violet-500 focus:border-transparent placeholder:text-[#71717a]';
const labelClass = 'block text-sm font-medium text-[#a1a1aa] mb-1';
const infoBoxClass =
  'p-4 border-l-2 border-violet-500 bg-violet-500/5 text-[#a1a1aa] rounded-lg text-sm';

const isHttpUrl = (s: string) => /^https?:\/\//i.test(s);

/** McMaster-Carr rows get the product-API auto-fetch; matched on the
 *  normalized name so "McMaster-Carr", "McMaster Carr" and "mcmaster" all hit. */
const isMcmasterVendor = (name: string) =>
  name.toLowerCase().replace(/[^a-z0-9]/g, '').includes('mcmaster');

/** Fallback storefront link for vendors with no website_url on file. */
const webSearchUrl = (name: string) =>
  `https://www.google.com/search?q=${encodeURIComponent(name)}`;

/** Extracts a leading numeric value from strings like "2.5 lb" or "12 g"
 *  (McMaster weight specs may carry units; the wizard's weight field is numeric). */
const parseLeadingNumber = (s?: string | null): number | null => {
  if (!s) return null;
  const m = s.trim().match(/^(-?\d+(?:\.\d+)?)/);
  return m ? Number(m[1]) : null;
};

const formatBytes = (n: number) => {
  if (n < 1024) return `${n} B`;
  if (n < 1024 * 1024) return `${(n / 1024).toFixed(1)} KiB`;
  return `${(n / (1024 * 1024)).toFixed(1)} MiB`;
};

interface DbVendor {
  id: number;
  name: string;
  description: string | null;
  /** Storefront URL from the vendors table; null → wizard falls back to a web search. */
  websiteUrl: string | null;
}

interface UomOption {
  id: number;
  code: string;
  name: string;
}

interface BomOption {
  id: number;
  name: string;
  version: string;
  description: string | null;
}

interface AddAssetWizardProps {
  onBack: () => void;
}

const AddAssetWizard: React.FC<AddAssetWizardProps> = ({ onBack }) => {
  const [form, setForm] = useState<WizardForm>(INITIAL_FORM);
  const [step, setStep] = useState(0);
  const [uoms, setUoms] = useState<UomOption[]>([]);
  const [boms, setBoms] = useState<BomOption[]>([]);
  const [vendors, setVendors] = useState<DbVendor[]>([]);
  const [vendorsError, setVendorsError] = useState<string | null>(null);
  const [vendorQuery, setVendorQuery] = useState('');
  // Load-more clicks: 0 → first 3 rows, 1 → +3 more, 2 → everything.
  const [vendorClicks, setVendorClicks] = useState(0);
  const [drawingError, setDrawingError] = useState<string | null>(null);
  const [stepError, setStepError] = useState<string | null>(null);
  const [submitting, setSubmitting] = useState(false);
  const [success, setSuccess] = useState(false);
  const [error, setError] = useState<string | null>(null);
  const fileInputRef = useRef<HTMLInputElement>(null);
  // McMaster auto-fetch (Buy flow) — docs/mcmaster-api-research-brief.md
  const [mcmasterFetching, setMcmasterFetching] = useState(false);
  const [mcmasterInfo, setMcmasterInfo] = useState<McMasterProductInfo | null>(null);
  const [mcmasterError, setMcmasterError] = useState<string | null>(null);

  // Fetch UOMs; default the selection to "EA" (Each) per the seed data.
  useEffect(() => {
    api.unitOfMeasures
      .getAll()
      .then((rows: any[]) => {
        const options = rows.map((u) => ({ id: u.id, code: u.code, name: u.name }));
        setUoms(options);
        const ea = options.find((u) => String(u.code).toUpperCase() === 'EA');
        const preferred = ea ?? options[0];
        if (preferred) setForm((p) => ({ ...p, uomId: p.uomId === '' ? preferred.id : p.uomId }));
      })
      .catch(() => {
        /* Dropdown stays as-is; validation will catch a missing UOM. */
      });
  }, []);

  // Fetch existing BOMs for the Make flow's "link an existing BOM" option.
  // Unclaimed only — a BOM an asset already owns cannot be handed to this one.
  useEffect(() => {
    api.xboms
      .getAvailable()
      .then((rows: any[]) => {
        setBoms(rows.map((b) => ({ id: b.id, name: b.name ?? b.version, version: b.version, description: b.description ?? null })));
      })
      .catch(() => {});
  }, []);

  // Fetch every vendor for the Buy flow's picker — the list is built from the
  // `vendors` table (no hardcoded COTS trio). Endpoints serialize snake_case.
  useEffect(() => {
    api.vendors
      .getAll()
      .then((rows: any[]) =>
        setVendors(
          rows.map((v) => ({
            id: Number(v.id),
            name: v.vendor_name,
            description: v.description ?? null,
            websiteUrl: v.website_url ?? null,
          })),
        ),
      )
      .catch((e) =>
        setVendorsError(e instanceof Error ? e.message : 'Failed to load vendors.'),
      );
  }, []);

  const steps = useMemo(
    () =>
      form.assetType === 'buy'
        ? ['Type', 'Vendor & Product', 'Item Details', 'Review']
        : ['Type', 'Asset Details', 'BOM', 'Review'],
    [form.assetType],
  );

  const isLastStep = step === steps.length - 1;

  const set = <K extends keyof WizardForm>(key: K, value: WizardForm[K]) => {
    setForm((p) => ({ ...p, [key]: value }));
    setStepError(null);
  };

  // ── CAD drawing upload ─────────────────────────────────────────────
  const handleDrawingFile = (file: File | undefined) => {
    setDrawingError(null);
    if (!file) return;
    if (file.size > MAX_DRAWING_BYTES) {
      setDrawingError(`File is too large (${formatBytes(file.size)}). Maximum is ${formatBytes(MAX_DRAWING_BYTES)}.`);
      return;
    }
    const reader = new FileReader();
    reader.onload = () => {
      const dataUrl = String(reader.result ?? '');
      const base64 = dataUrl.includes(',') ? dataUrl.split(',')[1] : dataUrl;
      setForm((p) => ({ ...p, cadDrawing: { name: file.name, size: file.size, base64 } }));
    };
    reader.onerror = () => setDrawingError('Failed to read the selected file.');
    reader.readAsDataURL(file);
  };

  const clearDrawing = () => {
    setForm((p) => ({ ...p, cadDrawing: null }));
    if (fileInputRef.current) fileInputRef.current.value = '';
  };

  // ── Vendor filtering ───────────────────────────────────────────────
  const visibleVendors = useMemo(() => {
    const q = vendorQuery.trim().toLowerCase();
    if (!q) return vendors;
    return vendors.filter(
      (v) => v.name.toLowerCase().includes(q) || (v.description ?? '').toLowerCase().includes(q),
    );
  }, [vendorQuery, vendors]);

  // Page the (filtered) list: 3 rows on load, first "load more" adds 3 more,
  // second shows everything. Searching usually narrows it below the limit.
  const shownVendors =
    vendorClicks >= 2 ? visibleVendors : visibleVendors.slice(0, (vendorClicks + 1) * 3);

  const selectedVendor = vendors.find((v) => v.id === form.vendorId) ?? null;

  // ── McMaster auto-fetch (Buy flow) ────────────────────────────────
  // Pulls name/cost/dimensions/weight/UOM from the official McMaster-Carr
  // Product Information API via our backend proxy. Values pre-fill the form
  // but everything stays editable; manual entry is always the fallback.
  const isMcmaster = selectedVendor != null && isMcmasterVendor(selectedVendor.name);
  const canFetchMcmaster = isMcmaster && isHttpUrl(form.productUrl.trim());

  const handleMcmasterFetch = async () => {
    if (mcmasterFetching || !canFetchMcmaster) return;
    setMcmasterError(null);
    setMcmasterFetching(true);
    try {
      const info = await api.mcmaster.product(form.productUrl.trim());
      setMcmasterInfo(info);
      setForm((p) => {
        const uom = info.uomCode
          ? uoms.find((u) => u.code.toUpperCase() === info.uomCode!.toUpperCase())
          : undefined;
        const weightNum = parseLeadingNumber(info.weight);
        return {
          ...p,
          // Name is only filled when empty; fetched values overwrite
          // cost/dims/weight/UOM because fetching was an explicit action.
          name: p.name.trim() ? p.name : info.name,
          unitCost: info.unitCost != null && info.unitCost !== '' ? String(info.unitCost) : p.unitCost,
          dimensions: info.dimensions && info.dimensions.trim() ? info.dimensions : p.dimensions,
          weight: weightNum != null ? String(weightNum) : p.weight,
          uomId: uom ? uom.id : p.uomId,
        };
      });
    } catch (e) {
      setMcmasterInfo(null);
      setMcmasterError(e instanceof Error ? e.message : 'Could not fetch product details.');
    } finally {
      setMcmasterFetching(false);
    }
  };

  // ── Per-step validation ────────────────────────────────────────────
  const validateStep = (): string | null => {
    if (step === 0) {
      return form.assetType ? null : 'Choose an asset type to continue.';
    }
    if (step === 1) {
      if (form.assetType === 'make') {
        if (!form.assetCode.trim()) return 'Asset Code is required.';
        if (!form.name.trim()) return 'Name is required.';
        if (form.uomId === '') return 'Unit of Measure is required.';
        if (form.weight.trim() && !(Number(form.weight) > 0)) return 'Weight must be a positive number.';
        return null;
      }
      // Buy: vendor & product step
      if (form.vendorId == null) return 'Select a vendor to continue.';
      if (!isHttpUrl(form.productUrl.trim())) {
        return 'Paste the product link from the vendor site (it must start with http:// or https://).';
      }
      return null;
    }
    if (step === 2) {
      if (form.assetType === 'buy') {
        if (!form.assetCode.trim()) return 'Asset Code is required.';
        if (!form.name.trim()) return 'Name is required.';
        if (form.uomId === '') return 'Unit of Measure is required.';
        const cost = Number(form.unitCost);
        if (!form.unitCost.trim() || Number.isNaN(cost) || cost < 0) {
          return 'Unit Cost is required and must be a number (e.g. 12.99).';
        }
        if (form.weight.trim() && !(Number(form.weight) > 0)) return 'Weight must be a positive number.';
        return null;
      }
      // Make: BOM step
      if (form.bomChoice === 'existing' && form.existingBomId === '') {
        return 'Pick a BOM to link, or choose a different option.';
      }
      return null;
    }
    return null;
  };

  const goNext = () => {
    const problem = validateStep();
    if (problem) {
      setStepError(problem);
      return;
    }
    setStepError(null);
    setStep((s) => s + 1);
  };

  const goBack = () => {
    setStepError(null);
    setStep((s) => Math.max(0, s - 1));
  };

  // The type pick is step 0's only decision — choosing a panel (mouse click
  // or keyboard) selects it and advances immediately.
  const chooseAssetType = (key: AssetType) => {
    set('assetType', key);
    setStep(1);
  };

  // ── Final submit ───────────────────────────────────────────────────
  const handleSubmit = async () => {
    setError(null);
    setSubmitting(true);
    try {
      const payload: Record<string, unknown> = {
        asset_code: form.assetCode.trim(),
        name: form.name.trim(),
        unitOfMeasureId: Number(form.uomId),
        procurementType: form.assetType,
      };
      if (form.description.trim()) payload.description = form.description.trim();
      if (form.weight.trim()) payload.weight = form.weight.trim();
      if (form.dimensions.trim()) payload.dimensions = form.dimensions.trim();

      if (form.assetType === 'make') {
        // Spec §2.b: category and status are automatic for Make assets.
        payload.category = 'part_design';
        payload.status = 'design_draft';
        if (form.cadDrawing) {
          payload.cadDrawing = form.cadDrawing.base64;
          payload.cadDrawingFilename = form.cadDrawing.name;
        }
      } else if (form.assetType === 'buy') {
        // A bought asset starts life in ordering, not design — the backend
        // rejects any other pair with a 422, and the Item Details step shows
        // both as locked.
        payload.category = 'order_serialization';
        payload.status = 'planned_scheduled';
        // The picker lists `vendors` table rows, so vendorId is a valid FK.
        payload.vendorId = form.vendorId;
        payload.unitCost = form.unitCost.trim();
        payload.productUrl = form.productUrl.trim();
      }

      // Set after the Make/Buy split so both flows send it; the backend reads
      // either casing (spec 2026-12-24, decision 6).
      payload.isEquipment = form.isEquipment;

      const created: any = await api.assets.create(payload);
      const newAssetId = created?.id as number | undefined;

      // Make flow BOM follow-up (spec §2.e).
      if (form.assetType === 'make' && newAssetId) {
        if (form.bomChoice === 'existing' && form.existingBomId !== '') {
          await api.xboms.update(Number(form.existingBomId), { asset_id: newAssetId });
        } else if (form.bomChoice === 'new') {
          // Hand off to the New BOM page, pre-linked to the new asset.
          moduleNavigator.navigateTo(`/boms/new?asset_id=${newAssetId}`);
          return;
        }
      }

      setSuccess(true);
      setTimeout(() => onBack(), 1400);
    } catch (err: unknown) {
      setError(err instanceof Error ? err.message : 'Failed to create asset');
    } finally {
      setSubmitting(false);
    }
  };

  // ── Review summary rows ────────────────────────────────────────────
  const uomLabel = (() => {
    const u = uoms.find((x) => x.id === form.uomId);
    return u ? `${u.code} — ${u.name}` : '—';
  })();

  const reviewRows: Array<[string, React.ReactNode]> = [
    ['Asset type', form.assetType === 'buy' ? 'Buy (Off-the-shelf)' : 'Make (In-house)'],
    ['Asset Code', form.assetCode.trim() || '—'],
    ['Name', form.name.trim() || '—'],
  ];
  if (form.assetType === 'make') {
    reviewRows.push(
      ['Category', 'Part Design (automatic)'],
      ['Status', 'Design Draft (automatic)'],
      ['CAD drawing', form.cadDrawing ? `${form.cadDrawing.name} (${formatBytes(form.cadDrawing.size)})` : 'None'],
      [
        'BOM',
        form.bomChoice === 'existing'
          ? `Link BOM #${form.existingBomId}`
          : form.bomChoice === 'new'
            ? 'Create a new BOM after saving'
            : 'Skip',
      ],
    );
  } else {
    reviewRows.push(
      ['Vendor', selectedVendor?.name ?? '—'],
      ['Product link', form.productUrl.trim() ? (
        <a href={form.productUrl.trim()} target="_blank" rel="noopener noreferrer" className="text-violet-400 hover:text-violet-300 underline underline-offset-2 break-all">
          {form.productUrl.trim()}
        </a>
      ) : '—'],
      ['Unit cost', form.unitCost.trim() ? `$${form.unitCost.trim()}` : '—'],
    );
    if (mcmasterInfo) {
      reviewRows.push([
        'McMaster part',
        `${mcmasterInfo.partNumber} — fetched via McMaster-Carr API${
          mcmasterInfo.discontinued ? ' (discontinued)' : ''
        }`,
      ]);
    }
  }
  reviewRows.push(
    ['Weight', form.weight.trim() || '—'],
    ['Dimensions', form.dimensions.trim() || '—'],
    ['Unit of Measure', uomLabel],
  );
  if (form.assetType === 'make' && form.description.trim()) {
    reviewRows.splice(3, 0, ['Description', form.description.trim()]);
  }

  // ── Renderers ──────────────────────────────────────────────────────

  const renderTypeStep = () => (
    <div className="space-y-3">
      <p className="text-sm text-[#a1a1aa] mb-4">
        How will this asset be acquired? This decides which details the wizard asks for.
      </p>
      {(
        [
          {
            key: 'make' as const,
            title: 'Make',
            subtitle: 'Manufactured in-house',
            desc: 'Capture the design details, upload a CAD drawing, and optionally attach a BOM. Category is set to Part Design with status Design Draft.',
            disabled: false,
          },
          {
            key: 'buy' as const,
            title: 'Buy',
            subtitle: 'Purchased from a vendor / COTS',
            desc: 'Pick a vendor from the vendors list, shop their site, and paste the product link back here along with cost and dimensions. Category is set to Order and Serialization with status Planned Scheduled.',
            disabled: false,
          },
          {
            key: 'outsource' as const,
            title: 'Outsource',
            subtitle: 'Subcontract to another vendor',
            desc: 'Send a Make/Buy asset to a contract manufacturer. Requires the external-vendors module, which is not built yet.',
            disabled: true,
          },
        ] as Array<{ key: 'make' | 'buy' | 'outsource'; title: string; subtitle: string; desc: string; disabled: boolean }>
      ).map((opt) => {
        const selected = form.assetType === opt.key;
        return (
          <label
            key={opt.key}
            onClick={() => {
              // Clicking anywhere on an enabled panel picks the type and advances.
              if (!opt.disabled) chooseAssetType(opt.key as AssetType);
            }}
            className={`flex items-start gap-4 p-4 rounded-lg border transition-all duration-150 ${
              opt.disabled
                ? 'border-[#27272a] bg-[#1c1c1f] opacity-50 cursor-not-allowed'
                : selected
                  ? 'border-violet-500 bg-violet-500/10 cursor-pointer'
                  : 'border-[#3f3f46] bg-[#1c1c1f] hover:border-[#52525b] cursor-pointer'
            }`}
          >
            <input
              type="radio"
              name="assetType"
              value={opt.key}
              checked={selected}
              disabled={opt.disabled}
              onChange={() => {
                // Keyboard selection (arrows/space) advances too.
                if (!opt.disabled) chooseAssetType(opt.key as AssetType);
              }}
              className="mt-1 accent-violet-500"
            />
            <div>
              <div className="flex items-center gap-2">
                <span className="text-sm font-semibold text-[#fafafa]">{opt.title}</span>
                <span className="text-xs text-[#71717a]">— {opt.subtitle}</span>
                {opt.disabled && (
                  <span className="text-[10px] uppercase tracking-wide px-1.5 py-0.5 rounded bg-[#27272a] text-[#a1a1aa]">
                    Coming soon
                  </span>
                )}
              </div>
              <p className="text-sm text-[#a1a1aa] mt-1">{opt.desc}</p>
            </div>
          </label>
        );
      })}
    </div>
  );

  const renderMakeDetailsStep = () => (
    <div className="space-y-4">
      <div className={infoBoxClass}>
        Category is automatically set to <span className="text-[#fafafa]">Part Design</span> and status to{' '}
        <span className="text-[#fafafa]">Design Draft</span> for Make assets.
        Auto-populating weight/dimensions from CAD drawing metadata is on the roadmap — for now, fill them in manually if known.
      </div>

      <div className="grid grid-cols-1 md:grid-cols-2 gap-4">
        <div>
          <label className={labelClass}>Asset Code *</label>
          <input
            type="text"
            value={form.assetCode}
            onChange={(e) => set('assetCode', e.target.value)}
            placeholder="e.g. AST-001"
            className={inputClass}
          />
        </div>
        <div>
          <label className={labelClass}>Name *</label>
          <input
            type="text"
            value={form.name}
            onChange={(e) => set('name', e.target.value)}
            placeholder="e.g. Bracket Mounting Plate"
            className={inputClass}
          />
        </div>
        <label className="flex items-center gap-2 text-sm text-[#a1a1aa]">
          <input
            type="checkbox"
            checked={form.isEquipment}
            onChange={(e) => set('isEquipment', e.target.checked)}
            className="h-4 w-4 accent-violet-500"
          />
          Shop equipment (installable machine type)
        </label>
        <div>
          <label className={labelClass}>Weight</label>
          <input
            type="number"
            step="0.01"
            min="0"
            value={form.weight}
            onChange={(e) => set('weight', e.target.value)}
            placeholder="e.g. 150.5"
            className={inputClass}
          />
        </div>
        <div>
          <label className={labelClass}>Dimensions</label>
          <input
            type="text"
            value={form.dimensions}
            onChange={(e) => set('dimensions', e.target.value)}
            placeholder="e.g. 1200x800x1500mm"
            className={inputClass}
          />
        </div>
        <div>
          <label className={labelClass}>Unit of Measure *</label>
          <select
            value={form.uomId}
            onChange={(e) => set('uomId', e.target.value === '' ? '' : Number(e.target.value))}
            className={inputClass}
          >
            <option value="">Select a UOM...</option>
            {uoms.map((u) => (
              <option key={u.id} value={u.id}>
                {u.code} — {u.name}
              </option>
            ))}
          </select>
        </div>
      </div>

      <div>
        <label className={labelClass}>Description</label>
        <textarea
          value={form.description}
          onChange={(e) => set('description', e.target.value)}
          placeholder="Enter a description for this asset..."
          rows={2}
          className={`${inputClass} resize-y`}
        />
      </div>

      {/* CAD drawing upload (spec §2.c) */}
      <div>
        <label className={labelClass}>CAD Drawing</label>
        <input
          ref={fileInputRef}
          type="file"
          className="hidden"
          onChange={(e) => handleDrawingFile(e.target.files?.[0])}
        />
        {form.cadDrawing ? (
          <div className="flex items-center justify-between gap-3 p-3 rounded-md border border-[#3f3f46] bg-[#27272a]">
            <div className="flex items-center gap-3 min-w-0">
              <svg xmlns="http://www.w3.org/2000/svg" className="w-5 h-5 text-violet-400 shrink-0" viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeWidth="2" strokeLinecap="round" strokeLinejoin="round">
                <path d="M14 2H6a2 2 0 0 0-2 2v16a2 2 0 0 0 2 2h12a2 2 0 0 0 2-2V8z" />
                <path d="M14 2v6h6" />
              </svg>
              <div className="min-w-0">
                <div className="text-sm text-[#fafafa] truncate">{form.cadDrawing.name}</div>
                <div className="text-xs text-[#71717a]">{formatBytes(form.cadDrawing.size)}</div>
              </div>
            </div>
            <button
              type="button"
              onClick={clearDrawing}
              className="text-xs text-[#f87171] hover:text-red-400 transition-colors"
            >
              Remove
            </button>
          </div>
        ) : (
          <button
            type="button"
            onClick={() => fileInputRef.current?.click()}
            className="w-full p-4 border border-dashed border-[#3f3f46] rounded-md text-sm text-[#a1a1aa] hover:border-violet-500 hover:text-[#fafafa] transition-colors duration-150"
          >
            Click to upload the CAD drawing (STEP, SLDPRT, PDF, … — max {formatBytes(MAX_DRAWING_BYTES)})
          </button>
        )}
        {drawingError && <p className="text-sm text-[#f87171] mt-2">{drawingError}</p>}
      </div>
    </div>
  );

  const renderMakeBomStep = () => (
    <div className="space-y-3">
      <p className="text-sm text-[#a1a1aa]">
        Does this asset have a bill of materials? You can link an existing BOM, create a new one after
        saving, or skip this step.
      </p>
      {(
        [
          { key: 'skip' as const, title: 'Skip for now', desc: 'Add or link a BOM later from the BOM Management page.' },
          { key: 'existing' as const, title: 'Link an existing BOM', desc: 'Attach one of the BOMs no asset has claimed yet to this asset.' },
          { key: 'new' as const, title: 'Create a new BOM', desc: 'After the asset is saved, you will be taken to the New BOM page, pre-linked to this asset.' },
        ]
      ).map((opt) => {
        const selected = form.bomChoice === opt.key;
        return (
          <label
            key={opt.key}
            className={`flex items-start gap-4 p-4 rounded-lg border transition-all duration-150 cursor-pointer ${
              selected ? 'border-violet-500 bg-violet-500/10' : 'border-[#3f3f46] bg-[#1c1c1f] hover:border-[#52525b]'
            }`}
          >
            <input
              type="radio"
              name="bomChoice"
              checked={selected}
              onChange={() => set('bomChoice', opt.key)}
              className="mt-1 accent-violet-500"
            />
            <div>
              <div className="text-sm font-semibold text-[#fafafa]">{opt.title}</div>
              <p className="text-sm text-[#a1a1aa] mt-0.5">{opt.desc}</p>
            </div>
          </label>
        );
      })}

      {form.bomChoice === 'existing' && (
        <div className="pl-8">
          <label className={labelClass}>BOM</label>
          <select
            value={form.existingBomId}
            onChange={(e) => set('existingBomId', e.target.value === '' ? '' : Number(e.target.value))}
            className={inputClass}
          >
            <option value="">Select a BOM...</option>
            {boms.map((b) => (
              <option key={b.id} value={b.id}>
                {b.name}
                {b.description ? ` — ${b.description}` : ''}
                {` (v${b.version})`}
              </option>
            ))}
          </select>
          {boms.length === 0 && (
            <p className="text-xs text-[#71717a] mt-1">
              No BOMs exist yet — create one from the BOM Management page first, or choose “Create a new BOM”.
            </p>
          )}
        </div>
      )}
    </div>
  );

  const renderBuyVendorStep = () => (
    <div className="space-y-4">
      {/* Vendor search (spec §3.a) */}
      <div>
        <label className={labelClass}>Search vendors</label>
        <input
          type="text"
          value={vendorQuery}
          onChange={(e) => setVendorQuery(e.target.value)}
          placeholder="e.g. McMaster, electronics..."
          className={inputClass}
        />
      </div>

      {/* Vendor list — every row of the `vendors` table (spec §3.b) */}
      <div className="space-y-2">
        {shownVendors.map((v) => {
          const selected = form.vendorId === v.id;
          return (
            <div key={v.id}>
              <label
                className={`flex items-center gap-4 p-3 rounded-lg border transition-all duration-150 cursor-pointer ${
                  selected ? 'border-violet-500 bg-violet-500/10' : 'border-[#3f3f46] bg-[#1c1c1f] hover:border-[#52525b]'
                }`}
              >
                <input
                  type="radio"
                  name="vendor"
                  checked={selected}
                  onChange={() => {
                    set('vendorId', v.id);
                    setMcmasterInfo(null);
                    setMcmasterError(null);
                  }}
                  className="accent-violet-500"
                />
                <div>
                  <div className="text-sm font-semibold text-[#fafafa]">{v.name}</div>
                  {v.description && <div className="text-xs text-[#a1a1aa]">{v.description}</div>}
                </div>
              </label>
              {/* Once a vendor is picked: jump to their site + paste the link back (spec §3.c) */}
              {selected && (
                <div className="mt-2 p-4 rounded-lg border border-violet-500/40 bg-[#1c1c1f] space-y-3">
                  <div className="flex flex-wrap items-center gap-x-3 gap-y-1">
                    <span className="text-sm text-[#a1a1aa]">Shopping at</span>
                    <span className="text-sm font-semibold text-[#fafafa]">{v.name}</span>
                    <a
                      href={v.websiteUrl ?? webSearchUrl(v.name)}
                      target="_blank"
                      rel="noopener noreferrer"
                      className="inline-flex items-center gap-1.5 text-sm text-violet-400 hover:text-violet-300 underline underline-offset-2 break-all"
                    >
                      {v.websiteUrl ?? webSearchUrl(v.name)}
                      <svg xmlns="http://www.w3.org/2000/svg" className="w-3.5 h-3.5 shrink-0" viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeWidth="2" strokeLinecap="round" strokeLinejoin="round">
                        <path d="M18 13v6a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2V8a2 2 0 0 1 2-2h6" />
                        <polyline points="15 3 21 3 21 9" />
                        <line x1="10" y1="14" x2="21" y2="3" />
                      </svg>
                    </a>
                  </div>
                  {!v.websiteUrl && (
                    <p className="text-xs text-[#71717a]">
                      No website on file for this vendor — the link opens a web search for its name.
                    </p>
                  )}
                  <div>
                    <label className={labelClass}>Product link *</label>
                    <input
                      type="url"
                      value={form.productUrl}
                      onChange={(e) => {
                        set('productUrl', e.target.value);
                        setMcmasterInfo(null);
                        setMcmasterError(null);
                      }}
                      placeholder={`Paste the ${v.name} product URL here...`}
                      className={inputClass}
                    />
                    {isMcmaster ? (
                      <div className="space-y-2 mt-2">
                        <div className="flex flex-wrap items-center gap-3">
                          <button
                            type="button"
                            onClick={handleMcmasterFetch}
                            disabled={!canFetchMcmaster || mcmasterFetching}
                            className="inline-flex items-center gap-2 px-3 py-1.5 bg-violet-600 hover:bg-violet-500 disabled:opacity-50 disabled:cursor-not-allowed rounded-md text-sm font-medium text-white transition-colors duration-150"
                          >
                            {mcmasterFetching ? 'Fetching…' : 'Fetch details'}
                          </button>
                          <span className="text-xs text-[#71717a]">
                            Auto-fills name, cost, dimensions, weight &amp; UOM from the McMaster-Carr API —
                            everything stays editable on the next step.
                          </span>
                        </div>
                        {mcmasterError && <p className="text-xs text-red-400">{mcmasterError}</p>}
                        {mcmasterInfo && (
                          <div className="flex items-center gap-3 p-2 rounded-md border border-[#3f3f46] bg-[#27272a]">
                            {mcmasterInfo.imagePath && (
                              <img
                                src={api.mcmaster.imageUrl(mcmasterInfo.imagePath)}
                                alt=""
                                className="w-10 h-10 object-contain rounded bg-white shrink-0"
                              />
                            )}
                            <div className="text-xs text-[#a1a1aa]">
                              <span className="inline-flex items-center px-1.5 py-0.5 rounded bg-violet-500/15 text-violet-300 font-medium mr-2">
                                via McMaster API
                              </span>
                              Part {mcmasterInfo.partNumber}
                              {mcmasterInfo.productStatus && (
                                <span className={mcmasterInfo.discontinued ? 'text-amber-400' : 'text-emerald-400'}>
                                  {' '}· {mcmasterInfo.productStatus}
                                </span>
                              )}
                              {mcmasterInfo.unitCost != null && mcmasterInfo.unitCost !== '' && (
                                <span> · ${mcmasterInfo.unitCost}</span>
                              )}
                            </div>
                          </div>
                        )}
                        {mcmasterInfo?.discontinued && (
                          <p className="text-xs text-amber-400">
                            ⚠ This part is discontinued at McMaster-Carr.
                            {mcmasterInfo.suggestedProductUrl && (
                              <>
                                {' '}Suggested replacement:{' '}
                                <a
                                  href={mcmasterInfo.suggestedProductUrl}
                                  target="_blank"
                                  rel="noopener noreferrer"
                                  className="underline hover:text-amber-300"
                                >
                                  part {mcmasterInfo.suggestedPartNumber ?? '(see link)'}
                                </a>
                              </>
                            )}
                          </p>
                        )}
                      </div>
                    ) : (
                      <p className="text-xs text-[#71717a] mt-1.5">
                        Shop around on the vendor site, then paste the product link back here. McMaster-Carr links can
                        be auto-filled from their official API; the other vendors have no public product API yet, so
                        their details are entered manually on the next step.
                      </p>
                    )}
                  </div>
                </div>
              )}
            </div>
          );
        })}
        {visibleVendors.length === 0 && (
          vendorsError ? (
            <p className="text-sm text-[#f87171] py-2">{vendorsError}</p>
          ) : vendors.length === 0 ? (
            <p className="text-sm text-[#71717a] py-2">The vendors table is empty — nothing to buy from yet.</p>
          ) : (
            <p className="text-sm text-[#71717a] py-2">No vendors match “{vendorQuery}”.</p>
          )
        )}
        {shownVendors.length < visibleVendors.length && (
          <button
            type="button"
            onClick={() => setVendorClicks((c) => c + 1)}
            className="w-full py-2 rounded-lg border border-[#3f3f46] bg-[#1c1c1f] text-sm text-[#a1a1aa] hover:border-[#52525b] hover:text-[#fafafa] transition-colors duration-150"
          >
            {vendorClicks === 0
              ? `Load more (${visibleVendors.length - shownVendors.length} more)`
              : `Show all (${visibleVendors.length - shownVendors.length} more)`}
          </button>
        )}
      </div>
    </div>
  );

  const renderBuyDetailsStep = () => (
    <div className="space-y-4">
      <div className={infoBoxClass}>
        Category is automatically set to <span className="text-[#fafafa]">Order and Serialization</span> and status to{' '}
        <span className="text-[#fafafa]">Planned Scheduled</span> for Buy assets — a purchased item starts in
        ordering, not design.{' '}
        {mcmasterInfo
          ? 'Cost, dimensions, weight and unit of measure were pre-filled from the McMaster-Carr API — verify and adjust as needed.'
          : 'Pick the unit of measure, and enter cost/dimensions from the product page you linked. (McMaster-Carr links can be auto-filled on the previous step.)'}
      </div>

      <div className="grid grid-cols-1 md:grid-cols-2 gap-4">
        <div>
          <label className={labelClass}>Asset Code *</label>
          <input
            type="text"
            value={form.assetCode}
            onChange={(e) => set('assetCode', e.target.value)}
            placeholder="e.g. PUR-042"
            className={inputClass}
          />
        </div>
        <div>
          <label className={labelClass}>Name *</label>
          <input
            type="text"
            value={form.name}
            onChange={(e) => set('name', e.target.value)}
            placeholder="e.g. Socket Head Cap Screw M6x20"
            className={inputClass}
          />
        </div>
        <label className="flex items-center gap-2 text-sm text-[#a1a1aa]">
          <input
            type="checkbox"
            checked={form.isEquipment}
            onChange={(e) => set('isEquipment', e.target.checked)}
            className="h-4 w-4 accent-violet-500"
          />
          Shop equipment (installable machine type)
        </label>
        <div>
          <label className={labelClass}>Unit Cost (USD) *</label>
          <input
            type="number"
            step="0.01"
            min="0"
            value={form.unitCost}
            onChange={(e) => set('unitCost', e.target.value)}
            placeholder="e.g. 12.99"
            className={inputClass}
          />
        </div>
        <div>
          <label className={labelClass}>Unit of Measure *</label>
          <select
            value={form.uomId}
            onChange={(e) => set('uomId', e.target.value === '' ? '' : Number(e.target.value))}
            className={inputClass}
          >
            <option value="">Select a UOM...</option>
            {uoms.map((u) => (
              <option key={u.id} value={u.id}>
                {u.code} — {u.name}
              </option>
            ))}
          </select>
        </div>
        <div>
          <label className={labelClass}>Weight</label>
          <input
            type="number"
            step="0.01"
            min="0"
            value={form.weight}
            onChange={(e) => set('weight', e.target.value)}
            placeholder="e.g. 0.05"
            className={inputClass}
          />
        </div>
        <div>
          <label className={labelClass}>Dimensions</label>
          <input
            type="text"
            value={form.dimensions}
            onChange={(e) => set('dimensions', e.target.value)}
            placeholder="e.g. 6mm dia x 20mm long"
            className={inputClass}
          />
        </div>
      </div>

      <div>
        <label className={labelClass}>Description</label>
        <textarea
          value={form.description}
          onChange={(e) => set('description', e.target.value)}
          placeholder="Notes about the purchased item..."
          rows={2}
          className={`${inputClass} resize-y`}
        />
      </div>
    </div>
  );

  const renderReviewStep = () => (
    <div className="space-y-4">
      <p className="text-sm text-[#a1a1aa]">
        Review everything below. Creating the asset writes a new row to the Assets table.
      </p>
      <div className="rounded-lg border border-[#3f3f46] overflow-hidden">
        <table className="w-full border-collapse">
          <tbody>
            {reviewRows.map(([label, value], idx) => (
              <tr key={label} className={idx % 2 === 0 ? 'bg-[#1c1c1f]' : 'bg-[#18181b]'}>
                <td className="py-2.5 px-4 text-xs font-semibold text-[#a1a1aa] uppercase tracking-wider w-48 align-top">
                  {label}
                </td>
                <td className="py-2.5 px-4 text-sm text-[#e4e4e7]">{value}</td>
              </tr>
            ))}
          </tbody>
        </table>
      </div>
    </div>
  );

  const stepBody = () => {
    if (step === 0) return renderTypeStep();
    if (form.assetType === 'buy') {
      if (step === 1) return renderBuyVendorStep();
      if (step === 2) return renderBuyDetailsStep();
      return renderReviewStep();
    }
    if (step === 1) return renderMakeDetailsStep();
    if (step === 2) return renderMakeBomStep();
    return renderReviewStep();
  };

  return (
    <div className="p-6">
      {/* Header */}
      <div className="flex items-center gap-4 mb-6">
        <button
          onClick={onBack}
          className="inline-flex items-center gap-1 text-sm text-[#a1a1aa] hover:text-violet-400 transition-colors duration-150"
        >
          <svg xmlns="http://www.w3.org/2000/svg" className="w-4 h-4" viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeWidth="2" strokeLinecap="round" strokeLinejoin="round">
            <path d="M19 12H5M12 19l-7-7 7-7" />
          </svg>
          Back to Assets
        </button>
        <h2 className="text-xl font-semibold text-[#fafafa]">Add Asset</h2>
      </div>

      {/* Step indicator */}
      <ol className="flex items-center gap-2 mb-6">
        {steps.map((label, idx) => {
          const state = idx < step ? 'done' : idx === step ? 'current' : 'todo';
          return (
            <li key={label} className="flex items-center gap-2">
              <div className="flex items-center gap-2">
                <span
                  className={`flex items-center justify-center w-6 h-6 rounded-full text-xs font-semibold ${
                    state === 'done'
                      ? 'bg-violet-600 text-white'
                      : state === 'current'
                        ? 'bg-violet-600/20 text-violet-300 ring-2 ring-violet-500'
                        : 'bg-[#27272a] text-[#71717a]'
                  }`}
                >
                  {state === 'done' ? '✓' : idx + 1}
                </span>
                <span
                  className={`text-xs ${
                    state === 'current' ? 'text-[#fafafa] font-medium' : 'text-[#71717a]'
                  }`}
                >
                  {label}
                </span>
              </div>
              {idx < steps.length - 1 && <span className="w-6 h-px bg-[#3f3f46]" />}
            </li>
          );
        })}
      </ol>

      {/* Success banner */}
      {success && (
        <div className="p-4 border-l-2 border-[#10b981] bg-[rgba(16,185,129,0.06)] text-[#34d399] rounded-lg text-sm mb-4">
          ✓ Asset created successfully!
          {form.assetType === 'make' && form.bomChoice === 'existing' && form.existingBomId !== ''
            ? ' The selected BOM has been linked to it.'
            : ''}
          Redirecting...
        </div>
      )}

      {/* Error banners */}
      {stepError && (
        <div className="p-4 border border-[#ef4444]/30 bg-[rgba(239,68,68,0.05)] text-[#f87171] rounded-lg text-sm mb-4">
          {stepError}
        </div>
      )}
      {error && (
        <div className="p-4 border border-[#ef4444]/30 bg-[rgba(239,68,68,0.05)] text-[#f87171] rounded-lg text-sm mb-4">
          {error}
        </div>
      )}

      {/* Step body */}
      <div className="max-w-3xl">{stepBody()}</div>

      {/* Navigation */}
      <div className="flex items-center gap-3 mt-6">
        {!isLastStep ? (
          <>
            {step > 0 && (
              <button
                type="button"
                onClick={goBack}
                className="px-4 py-2 text-sm text-[#a1a1aa] hover:text-[#fafafa] transition-colors duration-150"
              >
                Back
              </button>
            )}
            <button
              type="button"
              onClick={goNext}
              disabled={success}
              className="inline-flex items-center gap-2 px-6 py-2 bg-violet-600 text-white rounded-md text-sm font-medium hover:bg-violet-700 hover:shadow-md hover:-translate-y-0.5 transition-all duration-200 disabled:opacity-50 disabled:cursor-not-allowed"
            >
              Next
              <svg xmlns="http://www.w3.org/2000/svg" className="w-4 h-4" viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeWidth="2" strokeLinecap="round" strokeLinejoin="round">
                <path d="M5 12h14M12 5l7 7-7 7" />
              </svg>
            </button>
          </>
        ) : (
          <>
            <button
              type="button"
              onClick={goBack}
              disabled={submitting || success}
              className="px-4 py-2 text-sm text-[#a1a1aa] hover:text-[#fafafa] transition-colors duration-150 disabled:opacity-50"
            >
              Back
            </button>
            <button
              type="button"
              onClick={handleSubmit}
              disabled={submitting || success}
              className="inline-flex items-center gap-2 px-6 py-2 bg-violet-600 text-white rounded-md text-sm font-medium hover:bg-violet-700 hover:shadow-md hover:-translate-y-0.5 transition-all duration-200 disabled:opacity-50 disabled:cursor-not-allowed"
            >
              {submitting ? (
                <>
                  <div className="w-4 h-4 border-2 border-white/30 border-t-white rounded-full animate-spin" />
                  Creating...
                </>
              ) : (
                'Create Asset'
              )}
            </button>
          </>
        )}
      </div>
    </div>
  );
};

export default AddAssetWizard;
