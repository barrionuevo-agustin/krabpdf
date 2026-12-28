import type { GetStaticPaths } from 'astro';
import { serveSpecimenSource, specimenSourcePaths } from '../../../components/press/specimen-html';

export const getStaticPaths: GetStaticPaths = () => specimenSourcePaths('en');
export const GET = serveSpecimenSource;
