// The drawing of every kind in kinds/biology.ts.
import type { BIOLOGY } from '../../kinds/biology';
import type { MoreOf } from '../../kinds';
import type { Sheet } from '../press';
import { circulation, heart } from './blood';
import { antibody, homeostasis, muscle } from './body';
import { bacterium, livingcell, virus } from './cells';
import { epidemic, logistic, predatorprey, selection } from './crowds';
import { carboncycle, metamorphosis, nitrogencycle } from './cycles';
import { meiosis, mitosis } from './division';
import { mutation, replication, translation } from './genes';
import { dihybrid, karyotype, pedigree } from './heredity';
import { crispr, operon, pcr } from './lab';
import { enzyme, osmosis } from './moves';
import { actionpotential, nerve, reflex, synapse } from './nerves';
import { digestion, lungs, nephron } from './organs';
import { flower, leaf, photosynthesis } from './plants';
import { brain, ear, eye } from './senses';
import { skin } from './skin';
import { germination, sap } from './sprout';
import { foodweb, trophic } from './webs';
import { chloroplast, membrane, mitochondrion } from './organelles';

export const BIOLOGY_DRAWN: { readonly [K in keyof typeof BIOLOGY]: (s: MoreOf<K>) => Sheet } = {
  livingcell, bacterium, virus, mitochondrion, chloroplast, membrane, mitosis, meiosis, osmosis, enzyme,
  replication, translation, mutation, pedigree, dihybrid, karyotype, operon, crispr, pcr,
  heart, circulation, lungs, digestion, nephron,
  nerve, synapse, actionpotential, reflex, brain, eye, ear, skin, muscle, antibody, homeostasis,
  photosynthesis, leaf, flower, germination, sap,
  foodweb, trophic, carboncycle, nitrogencycle, metamorphosis, predatorprey, logistic, epidemic, selection,
};
