import React from 'react';
import AssetBoard from '../components/AssetBoard';

/** `/development` — the asset swimlane board as its own module. The Assets
 *  page is the list; the board shows where each asset sits in its lifecycle,
 *  which ends at the handoff — production progress belongs to work orders. */
const Development: React.FC = () => <AssetBoard />;

export default Development;